#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // SQL 키워드
    Create,
    Table,
    Insert,
    Into,
    Select,
    From,
    Where,
    Values,
    Drop,       
    
    // 데이터 타입 키워드
    Integer,
    Text,
    Real,
    Blob,
    
    // 제약조건 키워드
    Primary,
    Key,
    Not,
    Null,
    
    // 식별자와 리터럴
    Identifier(String),
    IntegerLiteral(i64),
    StringLiteral(String),
    RealLiteral(f64),
    
    // 연산자와 구분자
    Equal,
    Star,
    Comma,
    Semicolon,
    LeftParen,
    RightParen,
    
    // 특수
    Eof,
    Unknown(char),
}

impl Token {
    pub fn keyword_from_str(s: &str) -> Option<Token> {
        match s.to_uppercase().as_str() {
            "CREATE" => Some(Token::Create),
            "TABLE" => Some(Token::Table),
            "INSERT" => Some(Token::Insert),
            "INTO" => Some(Token::Into),
            "SELECT" => Some(Token::Select),
            "FROM" => Some(Token::From),
            "WHERE" => Some(Token::Where),
            "VALUES" => Some(Token::Values),
            "DROP" => Some(Token::Drop),  
            "INTEGER" | "INT" => Some(Token::Integer),
            "TEXT" | "VARCHAR" => Some(Token::Text),
            "REAL" | "FLOAT" | "DOUBLE" => Some(Token::Real),
            "BLOB" => Some(Token::Blob),
            "PRIMARY" => Some(Token::Primary),
            "KEY" => Some(Token::Key),
            "NOT" => Some(Token::Not),
            "NULL" => Some(Token::Null),
            _ => None,
        }
    }
    
    pub fn to_debug_string(&self) -> String {
        match self {
            Token::Identifier(s) => format!("ID({})", s),
            Token::IntegerLiteral(n) => format!("INT({})", n),
            Token::StringLiteral(s) => format!("STR('{}')", s),
            Token::RealLiteral(f) => format!("REAL({})", f),
            Token::Unknown(c) => format!("UNKNOWN({})", c),
            _ => format!("{:?}", self),
        }
    }
}
