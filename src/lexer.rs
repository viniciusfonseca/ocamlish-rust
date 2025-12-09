use crate::error::{OcamlishError, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    
    // Identifiers
    Ident(String),
    
    // Keywords
    Let,
    In,
    If,
    Then,
    Else,
    Match,
    With,
    Fun,
    Rec,
    True,
    False,
    
    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    And,
    Or,
    Not,
    Assign,
    Arrow,
    Pipe,
    
    // Delimiters
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Comma,
    Semicolon,
    Colon,
    Dot,
    Pipe2,  // ||
    
    // Special
    Eof,
}

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    current_char: Option<char>,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        let chars: Vec<char> = input.chars().collect();
        let current_char = chars.get(0).copied();
        Lexer {
            input: chars,
            position: 0,
            current_char,
        }
    }
    
    fn advance(&mut self) {
        self.position += 1;
        self.current_char = self.input.get(self.position).copied();
    }
    
    fn peek(&self, offset: usize) -> Option<char> {
        self.input.get(self.position + offset).copied()
    }
    
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }
    
    fn skip_comment(&mut self) {
        if self.current_char == Some('(') && self.peek(1) == Some('*') {
            self.advance();
            self.advance();
            while let Some(ch) = self.current_char {
                if ch == '*' && self.peek(1) == Some(')') {
                    self.advance();
                    self.advance();
                    break;
                }
                self.advance();
            }
        }
    }
    
    fn read_string(&mut self, quote: char) -> Result<String> {
        let mut result = String::new();
        self.advance();
        
        while let Some(ch) = self.current_char {
            if ch == quote {
                self.advance();
                return Ok(result);
            }
            if ch == '\\' {
                self.advance();
                match self.current_char {
                    Some('n') => result.push('\n'),
                    Some('t') => result.push('\t'),
                    Some('r') => result.push('\r'),
                    Some('\\') => result.push('\\'),
                    Some('"') => result.push('"'),
                    Some('\'') => result.push('\''),
                    Some(c) => result.push(c),
                    None => {},
                }
            } else {
                result.push(ch);
            }
            self.advance();
        }
        
        Err(OcamlishError::LexError("Unterminated string".to_string()))
    }
    
    fn read_number(&mut self) -> Token {
        let mut num_str = String::new();
        let mut is_float = false;
        
        while let Some(ch) = self.current_char {
            if ch.is_ascii_digit() {
                num_str.push(ch);
                self.advance();
            } else if ch == '.' && self.peek(1).map_or(false, |c| c.is_ascii_digit()) {
                is_float = true;
                num_str.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        
        if is_float {
            Token::Float(num_str.parse().unwrap_or(0.0))
        } else {
            Token::Int(num_str.parse().unwrap_or(0))
        }
    }
    
    fn read_ident(&mut self) -> String {
        let mut ident = String::new();
        
        while let Some(ch) = self.current_char {
            if ch.is_alphanumeric() || ch == '_' || ch == '\'' {
                ident.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        
        ident
    }
    
    pub fn next_token(&mut self) -> Result<Token> {
        loop {
            self.skip_whitespace();
            
            if self.current_char == Some('(') && self.peek(1) == Some('*') {
                self.skip_comment();
            } else {
                break;
            }
        }
        
        match self.current_char {
            None => Ok(Token::Eof),
            Some(ch) => {
                match ch {
                    '+' => {
                        self.advance();
                        Ok(Token::Plus)
                    }
                    '-' => {
                        self.advance();
                        if self.current_char == Some('>') {
                            self.advance();
                            Ok(Token::Arrow)
                        } else {
                            Ok(Token::Minus)
                        }
                    }
                    '*' => {
                        self.advance();
                        Ok(Token::Star)
                    }
                    '/' => {
                        self.advance();
                        Ok(Token::Slash)
                    }
                    '%' => {
                        self.advance();
                        Ok(Token::Percent)
                    }
                    '=' => {
                        self.advance();
                        Ok(Token::Equal)
                    }
                    '<' => {
                        self.advance();
                        if self.current_char == Some('=') {
                            self.advance();
                            Ok(Token::LessEqual)
                        } else {
                            Ok(Token::Less)
                        }
                    }
                    '>' => {
                        self.advance();
                        if self.current_char == Some('=') {
                            self.advance();
                            Ok(Token::GreaterEqual)
                        } else {
                            Ok(Token::Greater)
                        }
                    }
                    '!' => {
                        self.advance();
                        if self.current_char == Some('=') {
                            self.advance();
                            Ok(Token::NotEqual)
                        } else {
                            Ok(Token::Not)
                        }
                    }
                    '&' => {
                        self.advance();
                        if self.current_char == Some('&') {
                            self.advance();
                            Ok(Token::And)
                        } else {
                            Err(OcamlishError::LexError("Unexpected character '&'".to_string()))
                        }
                    }
                    '|' => {
                        self.advance();
                        if self.current_char == Some('|') {
                            self.advance();
                            Ok(Token::Or)
                        } else if self.current_char == Some('>') {
                            self.advance();
                            Ok(Token::Pipe)
                        } else {
                            Ok(Token::Pipe2)
                        }
                    }
                    '(' => {
                        self.advance();
                        Ok(Token::LeftParen)
                    }
                    ')' => {
                        self.advance();
                        Ok(Token::RightParen)
                    }
                    '[' => {
                        self.advance();
                        Ok(Token::LeftBracket)
                    }
                    ']' => {
                        self.advance();
                        Ok(Token::RightBracket)
                    }
                    '{' => {
                        self.advance();
                        Ok(Token::LeftBrace)
                    }
                    '}' => {
                        self.advance();
                        Ok(Token::RightBrace)
                    }
                    ',' => {
                        self.advance();
                        Ok(Token::Comma)
                    }
                    ';' => {
                        self.advance();
                        Ok(Token::Semicolon)
                    }
                    ':' => {
                        self.advance();
                        Ok(Token::Colon)
                    }
                    '.' => {
                        self.advance();
                        Ok(Token::Dot)
                    }
                    '"' => {
                        let s = self.read_string('"')?;
                        Ok(Token::String(s))
                    }
                    '\'' => {
                        let s = self.read_string('\'')?;
                        Ok(Token::String(s))
                    }
                    _ if ch.is_ascii_digit() => Ok(self.read_number()),
                    _ if ch.is_alphabetic() || ch == '_' => {
                        let ident = self.read_ident();
                        let token = match ident.as_str() {
                            "let" => Token::Let,
                            "in" => Token::In,
                            "if" => Token::If,
                            "then" => Token::Then,
                            "else" => Token::Else,
                            "match" => Token::Match,
                            "with" => Token::With,
                            "fun" => Token::Fun,
                            "rec" => Token::Rec,
                            "true" => Token::Bool(true),
                            "false" => Token::Bool(false),
                            "and" => Token::And,
                            "or" => Token::Or,
                            "not" => Token::Not,
                            _ => Token::Ident(ident),
                        };
                        Ok(token)
                    }
                    _ => Err(OcamlishError::LexError(format!("Unexpected character: '{}'", ch))),
                }
            }
        }
    }
    
    pub fn tokenize(&mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            if token == Token::Eof {
                tokens.push(token);
                break;
            }
            tokens.push(token);
        }
        Ok(tokens)
    }
}
