use schema::{DataType, Value};

// 모든 SQL 문의 최상위 타입
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    CreateTable(CreateTableStatement),
    DropTable(DropTableStatement),
    Insert(InsertStatement),
    Select(SelectStatement),
}

// CREATE TABLE 문
#[derive(Debug, Clone, PartialEq)]
pub struct CreateTableStatement {
    pub table_name: String,
    pub columns: Vec<ColumnDefinition>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnDefinition {
    pub name: String,
    pub data_type: DataType,
    pub is_primary_key: bool,
    pub is_not_null: bool,
}

// DROP TABLE 문
#[derive(Debug, Clone, PartialEq)]
pub struct DropTableStatement {
    pub table_name: String,
}

// INSERT 문
#[derive(Debug, Clone, PartialEq)]
pub struct InsertStatement {
    pub table_name: String,
    pub values: Vec<Value>,
}

// SELECT 문
#[derive(Debug, Clone, PartialEq)]
pub struct SelectStatement {
    pub columns: SelectColumns,
    pub table_name: String,
    pub where_clause: Option<WhereClause>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SelectColumns {
    All,
    Specific(Vec<String>),
}

// WHERE 절
#[derive(Debug, Clone, PartialEq)]
pub struct WhereClause {
    pub condition: Condition,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Condition {
    Equal {
        column: String,
        value: Value,
    },
}

// 구현 메서드들
impl CreateTableStatement {
    pub fn new(table_name: String) -> Self {
        Self {
            table_name,
            columns: Vec::new(),
        }
    }

    pub fn add_column(mut self, column: ColumnDefinition) -> Self {
        self.columns.push(column);
        self
    }

    pub fn display(&self) -> String {
        let mut result = format!("CREATE TABLE {} (", self.table_name);
        
        for (i, col) in self.columns.iter().enumerate() {
            if i > 0 {
                result.push_str(", ");
            }
            result.push_str(&format!("{} {}", col.name, col.data_type.to_string()));
            
            if col.is_primary_key {
                result.push_str(" PRIMARY KEY");
            } else if col.is_not_null {
                result.push_str(" NOT NULL");
            }
        }
        
        result.push(')');
        result
    }
}

impl ColumnDefinition {
    pub fn new(name: String, data_type: DataType) -> Self {
        Self {
            name,
            data_type,
            is_primary_key: false,
            is_not_null: false,
        }
    }

    pub fn primary_key(mut self) -> Self {
        self.is_primary_key = true;
        self.is_not_null = true;
        self
    }

    pub fn not_null(mut self) -> Self {
        self.is_not_null = true;
        self
    }
}

impl DropTableStatement {
    pub fn new(table_name: String) -> Self {
        Self { table_name }
    }

    pub fn display(&self) -> String {
        format!("DROP TABLE {}", self.table_name)
    }
}

impl InsertStatement {
    pub fn new(table_name: String, values: Vec<Value>) -> Self {
        Self {
            table_name,
            values,
        }
    }
}

impl SelectStatement {
    pub fn new(columns: SelectColumns, table_name: String) -> Self {
        Self {
            columns,
            table_name,
            where_clause: None,
        }
    }

    pub fn with_where(mut self, where_clause: WhereClause) -> Self {
        self.where_clause = Some(where_clause);
        self
    }

    pub fn display(&self) -> String {
        let mut result = String::from("SELECT ");
        
        match &self.columns {
            SelectColumns::All => result.push('*'),
            SelectColumns::Specific(cols) => result.push_str(&cols.join(", ")),
        }
        
        result.push_str(&format!(" FROM {}", self.table_name));
        
        if let Some(where_clause) = &self.where_clause {
            result.push_str(" WHERE ");
            let Condition::Equal { column, value } = &where_clause.condition;
            result.push_str(&format!("{} = {:?}", column, value));
        }
        
        result
    }
}

impl WhereClause {
    pub fn equal(column: String, value: Value) -> Self {
        Self {
            condition: Condition::Equal { column, value },
        }
    }
}

// Statement 메서드들 (에러 수정된 부분)
impl Statement {
    pub fn statement_type(&self) -> &'static str {
        match self {
            Statement::CreateTable(_) => "CREATE TABLE",
            Statement::DropTable(_) => "DROP TABLE",  // 추가된 부분
            Statement::Insert(_) => "INSERT",
            Statement::Select(_) => "SELECT",
        }
    }
}
