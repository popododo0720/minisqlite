use core::{DbResult, DbError};
use schema::{DataType, Value};
use crate::token::Token;
use crate::lexer::Lexer;
use crate::ast::*;

pub struct SqlParser {
    tokens: Vec<Token>,
    position: usize,
}

impl SqlParser {
    pub fn new(sql: &str) -> Self {
        let mut lexer = Lexer::new(sql);
        let tokens = lexer.tokenize();
        
        Self {
            tokens,
            position: 0,
        }
    }

    fn current_token(&self) -> &Token {
        self.tokens.get(self.position).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn expect_token(&mut self, expected: Token) -> DbResult<()> {
        if std::mem::discriminant(self.current_token()) == std::mem::discriminant(&expected) {
            self.advance();
            Ok(())
        } else {
            Err(DbError::CorruptedHeader)
        }
    }

    fn parse_identifier(&mut self) -> DbResult<String> {
        match self.current_token() {
            Token::Identifier(name) => {
                let result = name.clone();
                self.advance();
                Ok(result)
            }
            _ => Err(DbError::CorruptedHeader),
        }
    }

    fn parse_data_type(&mut self) -> DbResult<DataType> {
        let data_type = match self.current_token() {
            Token::Integer => DataType::Integer,
            Token::Text => DataType::Text,
            Token::Real => DataType::Real,
            Token::Blob => DataType::Blob,
            _ => return Err(DbError::CorruptedHeader),
        };
        
        self.advance();
        Ok(data_type)
    }

    fn parse_value(&mut self) -> DbResult<Value> {
        let value = match self.current_token() {
            Token::IntegerLiteral(n) => Value::Integer(*n),
            Token::StringLiteral(s) => Value::Text(s.clone()),
            Token::RealLiteral(f) => Value::Real(*f),
            Token::Null => Value::Null,
            _ => return Err(DbError::CorruptedHeader),
        };
        
        self.advance();
        Ok(value)
    }

    fn parse_create_table(&mut self) -> DbResult<CreateTableStatement> {
        self.expect_token(Token::Create)?;
        self.expect_token(Token::Table)?;
        
        let table_name = self.parse_identifier()?;
        self.expect_token(Token::LeftParen)?;
        
        let mut columns = Vec::new();
        
        if !matches!(self.current_token(), Token::RightParen) {
            columns.push(self.parse_column_definition()?);
            
            while matches!(self.current_token(), Token::Comma) {
                self.advance();
                columns.push(self.parse_column_definition()?);
            }
        }
        
        self.expect_token(Token::RightParen)?;
        
        Ok(CreateTableStatement {
            table_name,
            columns,
        })
    }

    fn parse_column_definition(&mut self) -> DbResult<ColumnDefinition> {
        let name = self.parse_identifier()?;
        let data_type = self.parse_data_type()?;
        
        let mut column = ColumnDefinition::new(name, data_type);
        
        while matches!(self.current_token(), Token::Primary | Token::Not) {
            match self.current_token() {
                Token::Primary => {
                    self.advance();
                    self.expect_token(Token::Key)?;
                    column = column.primary_key();
                }
                Token::Not => {
                    self.advance();
                    self.expect_token(Token::Null)?;
                    column = column.not_null();
                }
                _ => break,
            }
        }
        
        Ok(column)
    }

    fn parse_drop_table(&mut self) -> DbResult<DropTableStatement> {
        self.expect_token(Token::Drop)?;
        self.expect_token(Token::Table)?;
        
        let table_name = self.parse_identifier()?;
        
        Ok(DropTableStatement::new(table_name))
    }

    fn parse_insert(&mut self) -> DbResult<InsertStatement> {
        self.expect_token(Token::Insert)?;
        self.expect_token(Token::Into)?;
        
        let table_name = self.parse_identifier()?;
        self.expect_token(Token::Values)?;
        self.expect_token(Token::LeftParen)?;
        
        let mut values = Vec::new();
        
        if !matches!(self.current_token(), Token::RightParen) {
            values.push(self.parse_value()?);
            
            while matches!(self.current_token(), Token::Comma) {
                self.advance();
                values.push(self.parse_value()?);
            }
        }
        
        self.expect_token(Token::RightParen)?;
        
        Ok(InsertStatement {
            table_name,
            values,
        })
    }

    fn parse_select(&mut self) -> DbResult<SelectStatement> {
        self.expect_token(Token::Select)?;
        
        let columns = if matches!(self.current_token(), Token::Star) {
            self.advance();
            SelectColumns::All
        } else {
            let mut column_names = Vec::new();
            column_names.push(self.parse_identifier()?);
            
            while matches!(self.current_token(), Token::Comma) {
                self.advance();
                column_names.push(self.parse_identifier()?);
            }
            
            SelectColumns::Specific(column_names)
        };
        
        self.expect_token(Token::From)?;
        let table_name = self.parse_identifier()?;
        
        let where_clause = if matches!(self.current_token(), Token::Where) {
            self.advance();
            let column = self.parse_identifier()?;
            self.expect_token(Token::Equal)?;
            let value = self.parse_value()?;
            
            Some(WhereClause::equal(column, value))
        } else {
            None
        };
        
        let mut stmt = SelectStatement::new(columns, table_name);
        if let Some(where_clause) = where_clause {
            stmt = stmt.with_where(where_clause);
        }
        
        Ok(stmt)
    }

    pub fn parse(&mut self) -> DbResult<Statement> {
        match self.current_token() {
            Token::Create => Ok(Statement::CreateTable(self.parse_create_table()?)),
            Token::Drop => Ok(Statement::DropTable(self.parse_drop_table()?)), // 새로 추가
            Token::Insert => Ok(Statement::Insert(self.parse_insert()?)),
            Token::Select => Ok(Statement::Select(self.parse_select()?)),
            _ => Err(DbError::CorruptedHeader),
        }
    }
}

pub fn parse_sql(sql: &str) -> DbResult<Statement> {
    let mut parser = SqlParser::new(sql);
    parser.parse()
}
