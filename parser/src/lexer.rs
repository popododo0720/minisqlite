use crate::token::Token;

pub struct Lexer {
    input: Vec<char>,
    position: usize,      // 현재 문자 위치
    current_char: Option<char>,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        let chars: Vec<char> = input.chars().collect();
        let current_char = chars.get(0).copied();
        
        Self {
            input: chars,
            position: 0,
            current_char,
        }
    }

    // 다음 문자로 이동
    fn advance(&mut self) {
        self.position += 1;
        self.current_char = self.input.get(self.position).copied();
    }

    // 현재 문자가 공백인지 확인하고 건너뛰기
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    // 숫자 읽기 (정수 또는 실수)
    fn read_number(&mut self) -> Token {
        let start_pos = self.position;
        let mut is_real = false;

        // 숫자 부분 읽기
        while let Some(ch) = self.current_char {
            if ch.is_ascii_digit() {
                self.advance();
            } else if ch == '.' && !is_real {
                is_real = true;
                self.advance();
            } else {
                break;
            }
        }

        let number_str: String = self.input[start_pos..self.position].iter().collect();
        
        if is_real {
            Token::RealLiteral(number_str.parse().unwrap_or(0.0))
        } else {
            Token::IntegerLiteral(number_str.parse().unwrap_or(0))
        }
    }

    // 문자열 리터럴 읽기 ('...')
    fn read_string(&mut self) -> Token {
        self.advance(); // 시작 ' 건너뛰기
        let start_pos = self.position;

        while let Some(ch) = self.current_char {
            if ch == '\'' {
                break;
            }
            self.advance();
        }

        let string_content: String = self.input[start_pos..self.position].iter().collect();
        
        if self.current_char == Some('\'') {
            self.advance(); // 끝 ' 건너뛰기
        }

        Token::StringLiteral(string_content)
    }

    // 식별자 또는 키워드 읽기
    fn read_identifier(&mut self) -> Token {
        let start_pos = self.position;

        while let Some(ch) = self.current_char {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                self.advance();
            } else {
                break;
            }
        }

        let identifier: String = self.input[start_pos..self.position].iter().collect();
        
        // 키워드인지 확인
        Token::keyword_from_str(&identifier)
            .unwrap_or_else(|| Token::Identifier(identifier))
    }

    // 다음 토큰 반환
    pub fn next_token(&mut self) -> Token {
        loop {
            match self.current_char {
                None => return Token::Eof,
                
                Some(ch) if ch.is_whitespace() => {
                    self.skip_whitespace();
                    continue;
                }
                
                Some(ch) if ch.is_ascii_digit() => {
                    return self.read_number();
                }
                
                Some('\'') => {
                    return self.read_string();
                }
                
                Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {
                    return self.read_identifier();
                }
                
                Some('=') => {
                    self.advance();
                    return Token::Equal;
                }
                
                Some('*') => {
                    self.advance();
                    return Token::Star;
                }
                
                Some(',') => {
                    self.advance();
                    return Token::Comma;
                }
                
                Some(';') => {
                    self.advance();
                    return Token::Semicolon;
                }
                
                Some('(') => {
                    self.advance();
                    return Token::LeftParen;
                }
                
                Some(')') => {
                    self.advance();
                    return Token::RightParen;
                }
                
                Some(ch) => {
                    self.advance();
                    return Token::Unknown(ch);
                }
            }
        }
    }

    // 모든 토큰을 벡터로 반환 (디버깅용)
    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        
        loop {
            let token = self.next_token();
            let is_eof = matches!(token, Token::Eof);
            tokens.push(token);
            
            if is_eof {
                break;
            }
        }
        
        tokens
    }
}
