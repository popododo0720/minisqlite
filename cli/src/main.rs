use core::DbResult;
use storage::Database;
use btree::BTree;
use schema::{TableSchema, Column, Value, Record};
use parser::{parse_sql, Statement};
use std::io::{self, Write};
use std::collections::HashMap;

struct MiniSqlite {
    db: Database,
    tables: HashMap<String, (TableSchema, BTree)>,
    schema_btree: BTree,
    next_table_page: u32,
}

impl MiniSqlite {
    fn new(db_path: &str) -> DbResult<Self> {
        // 파일 존재 여부 확인
        let file_exists = std::path::Path::new(db_path).exists();
        println!("🔍 DB 파일 '{}' 존재 여부: {}", db_path, file_exists);
        
        if file_exists {
            let metadata = std::fs::metadata(db_path).unwrap();
            println!("   파일 크기: {} 바이트", metadata.len());
        }
        
        let mut db = Database::open_or_create(db_path)?;
        
        // 시스템 테이블을 항상 기존 페이지 열기로 시도
        let schema_btree = if file_exists {
            println!("   기존 파일이므로 시스템 테이블 열기 시도");
            BTree::open_or_create(&mut db, 1)?
        } else {
            println!("   새 파일이므로 시스템 테이블 생성");
            BTree::new(&mut db, 1)?
        };
        
        let mut sqlite = Self {
            db,
            tables: HashMap::new(),
            schema_btree,
            next_table_page: 2,
        };
        
        sqlite.load_all_schemas()?;
        
        Ok(sqlite)
    }

    fn debug_schema_storage(&mut self) -> DbResult<()> {
        println!("🔍 시스템 테이블 디버깅:");
        
        match self.schema_btree.get_all_records(&mut self.db) {
            Ok(records) => {
                println!("   시스템 테이블 레코드 수: {}", records.len());
                for (id, data) in &records {
                    println!("   레코드 ID {}: {} 바이트", id, data.len());
                    
                    // 첫 10바이트 출력해서 데이터 확인
                    let preview: Vec<String> = data.iter().take(10)
                        .map(|b| format!("{:02x}", b))
                        .collect();
                    println!("     데이터 미리보기: {}", preview.join(" "));
                }
            }
            Err(e) => {
                println!("   시스템 테이블 읽기 실패: {:?}", e);
            }
        }
        
        Ok(())
    }

    fn load_all_schemas(&mut self) -> DbResult<()> {
        println!("📂 저장된 스키마들을 로드하는 중...");
        
        match self.schema_btree.get_all_records(&mut self.db) {
            Ok(schema_records) => {
                let record_count = schema_records.len();
                println!("   발견된 스키마 레코드 수: {}", record_count);
                
                for (table_id, schema_bytes) in &schema_records {
                    println!("   스키마 ID {} 처리 중 ({} 바이트)...", table_id, schema_bytes.len());
                    
                    match TableSchema::deserialize(schema_bytes) {
                        Ok(schema) => {
                            let table_page = (*table_id + 1) as u32;
                            let btree = BTree::open_or_create(&mut self.db, table_page)?;
                            
                            self.tables.insert(schema.name.clone(), (schema.clone(), btree));
                            self.next_table_page = self.next_table_page.max(table_page + 1);
                            
                            println!("   ✅ 테이블 '{}' 로드됨 (페이지 {})", schema.name, table_page);
                        }
                        Err(e) => {
                            println!("   ❌ 스키마 복원 실패 (ID: {}): {:?}", table_id, e);
                        }
                    }
                }
                
                if record_count == 0 {
                    println!("   (저장된 스키마 없음)");
                } else {
                    println!("   총 {} 개 테이블 로드 완료", record_count);
                }
            }
            Err(e) => {
                println!("   스키마 로드 실패: {:?}", e);
            }
        }
        
        Ok(())
    }

    fn save_schema(&mut self, schema: &TableSchema, table_id: i32) -> DbResult<()> {
        let schema_bytes = schema.serialize();
        println!("💾 스키마 '{}' 저장 중... ({} 바이트)", schema.name, schema_bytes.len());
        
        self.schema_btree.insert_record(&mut self.db, table_id, schema_bytes)?;
        println!("   ✅ 스키마 '{}' 영구 저장됨 (ID: {})", schema.name, table_id);
        Ok(())
    }

    fn execute_sql(&mut self, sql: &str) -> DbResult<()> {
        let statement = parse_sql(sql.trim())?;
        
        match statement {
            Statement::CreateTable(create_stmt) => {
                self.execute_create_table(create_stmt)
            }
            Statement::DropTable(drop_stmt) => {
                self.execute_drop_table(drop_stmt)
            }
            Statement::Insert(insert_stmt) => {
                self.execute_insert(insert_stmt)
            }
            Statement::Select(select_stmt) => {
                self.execute_select(select_stmt)
            }
        }
    }

    fn execute_create_table(&mut self, create_stmt: parser::ast::CreateTableStatement) -> DbResult<()> {
        let table_name = create_stmt.table_name.clone();
        
        if self.tables.contains_key(&table_name) {
            println!("❌ 테이블 '{}'이 이미 존재합니다", table_name);
            return Ok(());
        }
        
        let mut schema = TableSchema::new(table_name.clone());
        for col_def in create_stmt.columns {
            let mut column = Column::new(col_def.name, col_def.data_type);
            if col_def.is_primary_key {
                column = column.primary_key();
            } else if col_def.is_not_null {
                column = column.not_null();
            }
            schema = schema.add_column(column);
        }
        
        let table_page = self.next_table_page;
        let table_id = (table_page - 1) as i32;
        let btree = BTree::new(&mut self.db, table_page)?;
        self.next_table_page += 1;
        
        self.save_schema(&schema, table_id)?;
        
        self.tables.insert(table_name.clone(), (schema, btree));
        
        println!("✅ 테이블 '{}'이 생성되었습니다 (페이지 {})", table_name, table_page);
        Ok(())
    }

    fn execute_drop_table(&mut self, drop_stmt: parser::ast::DropTableStatement) -> DbResult<()> {
        let table_name = &drop_stmt.table_name;
        
        if self.tables.remove(table_name).is_some() {
            println!("✅ 테이블 '{}'이 삭제되었습니다", table_name);
        } else {
            println!("❌ 테이블 '{}'을 찾을 수 없습니다", table_name);
        }
        
        Ok(())
    }

    fn execute_insert(&mut self, insert_stmt: parser::ast::InsertStatement) -> DbResult<()> {
        let table_name = &insert_stmt.table_name;
        
        if !self.tables.contains_key(table_name) {
            println!("❌ 테이블 '{}'을 찾을 수 없습니다", table_name);
            return Ok(());
        }
        
        let (schema, btree) = self.tables.get(table_name).unwrap();
        
        let record = Record::new(insert_stmt.values);
        if let Err(_) = record.validate_against_schema(schema) {
            println!("❌ 데이터가 스키마에 맞지 않습니다");
            return Ok(());
        }
        
        let pk_value = record.primary_key_value(schema)?;
        if let Value::Integer(key) = pk_value {
            let record_bytes = record.serialize();
            
            match btree.insert_record(&mut self.db, *key as i32, record_bytes) {
                Ok(_) => {
                    println!("✅ 레코드가 저장되었습니다: {}", record.display(schema));
                }
                Err(e) => {
                    println!("❌ 레코드 저장 실패: {:?}", e);
                }
            }
        } else {
            println!("❌ PRIMARY KEY는 정수여야 합니다");
        }
        
        Ok(())
    }

    fn execute_select(&mut self, select_stmt: parser::ast::SelectStatement) -> DbResult<()> {
        let table_name = &select_stmt.table_name;
        
        if !self.tables.contains_key(table_name) {
            println!("❌ 테이블 '{}'을 찾을 수 없습니다", table_name);
            return Ok(());
        }
        
        let (schema, btree) = self.tables.get(table_name).unwrap();
        
        if let Some(where_clause) = &select_stmt.where_clause {
            let parser::ast::Condition::Equal { column: _, value } = &where_clause.condition;
            if let Value::Integer(key) = value {
                match btree.search_record(&mut self.db, *key as i32)? {
                    Some(record_bytes) => {
                        println!("📋 조회 결과 (키 = {}):", key);
                        
                        match Record::deserialize(&record_bytes) {
                            Ok(record) => {
                                println!("   {}", record.display(schema));
                            }
                            Err(_) => {
                                println!("   ❌ 레코드 복원 실패");
                            }
                        }
                    }
                    None => {
                        println!("❌ 키 {}에 대한 데이터를 찾을 수 없습니다", key);
                    }
                }
            }
        } else {
            println!("📋 테이블 '{}' 전체 조회 결과:", table_name);
            
            match btree.get_all_records(&mut self.db) {
                Ok(records) => {
                    if records.is_empty() {
                        println!("   (데이터 없음)");
                    } else {
                        for (key, record_bytes) in records {
                            print!("   ");
                            
                            match Record::deserialize(&record_bytes) {
                                Ok(record) => {
                                    println!("{}", record.display(schema));
                                }
                                Err(_) => {
                                    println!("키 {}: (복원 실패 - {} 바이트)", key, record_bytes.len());
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    println!("❌ 조회 실패: {:?}", e);
                }
            }
        }
        
        Ok(())
    }

    fn show_tables(&self) {
        if self.tables.is_empty() {
            println!("📋 생성된 테이블이 없습니다");
        } else {
            println!("📋 테이블 목록 ({} 개):", self.tables.len());
            for (table_name, (schema, _)) in &self.tables {
                println!("   • {} ({} 컬럼)", table_name, schema.column_count());
                
                for col in &schema.columns {
                    let mut flags = Vec::new();
                    if col.is_primary_key { flags.push("PK"); }
                    if col.is_not_null { flags.push("NOT NULL"); }
                    
                    let flag_str = if flags.is_empty() { 
                        String::new() 
                    } else { 
                        format!(" [{}]", flags.join(", ")) 
                    };
                    
                    println!("     - {}: {}{}", col.name, col.data_type.to_string(), flag_str);
                }
            }
        }
    }
}

fn main() -> DbResult<()> {
    println!("🗃️  Mini SQLite v0.6.2 - 디버깅 강화!");
    println!("   명령어: SQL 문장, .tables, .debug, .quit");
    println!();

    let mut mini_sqlite = MiniSqlite::new("persistent.db")?;

    loop {
        print!("mini-sqlite> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                let input = input.trim();
                
                if input.is_empty() {
                    continue;
                }
                
                match input {
                    ".quit" | ".exit" => {
                        println!("👋 종료합니다. 모든 데이터가 persistent.db에 저장되었습니다");
                        break;
                    }
                    ".tables" => {
                        mini_sqlite.show_tables();
                        continue;
                    }
                    ".debug" => {
                        mini_sqlite.debug_schema_storage()?;
                        continue;
                    }
                    _ => {}
                }
                
                match mini_sqlite.execute_sql(input) {
                    Ok(_) => {}
                    Err(e) => println!("❌ 에러: {:?}", e),
                }
            }
            Err(e) => {
                println!("❌ 입력 에러: {}", e);
                break;
            }
        }
    }

    Ok(())
}
