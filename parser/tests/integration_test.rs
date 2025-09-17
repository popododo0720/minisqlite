use parser::{parse_sql, Statement, SelectColumns, Lexer, Token};
use schema::{DataType, Value};

#[test]
fn test_create_table_parsing() {
    let sql = "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, age INTEGER)";
    let stmt = parse_sql(sql).unwrap();
    
    match stmt {
        Statement::CreateTable(create_stmt) => {
            assert_eq!(create_stmt.table_name, "users");
            assert_eq!(create_stmt.columns.len(), 3);
            
            // id 컬럼 확인
            let id_col = &create_stmt.columns[0];
            assert_eq!(id_col.name, "id");
            assert_eq!(id_col.data_type, DataType::Integer);
            assert!(id_col.is_primary_key);
            
            println!("✓ CREATE TABLE 파싱 성공: {}", create_stmt.display());
        }
        _ => panic!("CREATE TABLE로 파싱되어야 함"),
    }
}

#[test]
fn test_insert_parsing() {
    let sql = "INSERT INTO users VALUES (1, 'Alice', 25)";
    let stmt = parse_sql(sql).unwrap();
    
    match stmt {
        Statement::Insert(insert_stmt) => {
            assert_eq!(insert_stmt.table_name, "users");
            assert_eq!(insert_stmt.values.len(), 3);
            
            assert_eq!(insert_stmt.values[0], Value::Integer(1));
            assert_eq!(insert_stmt.values[1], Value::Text("Alice".to_string()));
            assert_eq!(insert_stmt.values[2], Value::Integer(25));
            
            println!("✓ INSERT 파싱 성공");
        }
        _ => panic!("INSERT로 파싱되어야 함"),
    }
}

#[test]
fn test_select_all_parsing() {
    let sql = "SELECT * FROM users";
    let stmt = parse_sql(sql).unwrap();
    
    match stmt {
        Statement::Select(select_stmt) => {
            assert_eq!(select_stmt.table_name, "users");
            assert!(matches!(select_stmt.columns, SelectColumns::All));
            assert!(select_stmt.where_clause.is_none());
            
            println!("✓ SELECT * 파싱 성공: {}", select_stmt.display());
        }
        _ => panic!("SELECT로 파싱되어야 함"),
    }
}

#[test]
fn test_select_with_where_parsing() {
    let sql = "SELECT id, name FROM users WHERE id = 1";
    let stmt = parse_sql(sql).unwrap();
    
    match stmt {
        Statement::Select(select_stmt) => {
            assert_eq!(select_stmt.table_name, "users");
            
            if let SelectColumns::Specific(columns) = &select_stmt.columns {
                assert_eq!(columns.len(), 2);
                assert_eq!(columns[0], "id");
                assert_eq!(columns[1], "name");
            } else {
                panic!("Specific columns로 파싱되어야 함");
            }
            
            assert!(select_stmt.where_clause.is_some());
            
            println!("✓ SELECT with WHERE 파싱 성공: {}", select_stmt.display());
        }
        _ => panic!("SELECT로 파싱되어야 함"),
    }
}

#[test]
fn test_lexer_tokenization() {
    let mut lexer = Lexer::new("CREATE TABLE test (id INTEGER)");
    let tokens = lexer.tokenize();
    
    assert!(matches!(tokens[0], Token::Create));
    assert!(matches!(tokens[1], Token::Table));
    assert!(matches!(tokens[2], Token::Identifier(ref s) if s == "test"));
    assert!(matches!(tokens[3], Token::LeftParen));
    assert!(matches!(tokens[4], Token::Identifier(ref s) if s == "id"));
    assert!(matches!(tokens[5], Token::Integer));
    assert!(matches!(tokens[6], Token::RightParen));
    assert!(matches!(tokens[7], Token::Eof));
    
    println!("✓ 렉서 토큰화 성공");
}