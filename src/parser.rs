use crate::ast::{Expr, BinOp, UnaryOp, Pattern};
use crate::error::{OcamlishError, Result};
use crate::lexer::{Token, Lexer};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(input: &str) -> Result<Self> {
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize()?;
        Ok(Parser {
            tokens,
            position: 0,
        })
    }
    
    fn current_token(&self) -> Token {
        self.tokens.get(self.position).cloned().unwrap_or(Token::Eof)
    }
    
    fn peek_token(&self, offset: usize) -> Token {
        self.tokens.get(self.position + offset).cloned().unwrap_or(Token::Eof)
    }
    
    fn advance(&mut self) {
        self.position += 1;
    }
    
    fn expect(&mut self, expected: Token) -> Result<()> {
        if self.current_token() == expected {
            self.advance();
            Ok(())
        } else {
            Err(OcamlishError::ParseError(format!(
                "Expected {:?}, got {:?}",
                expected,
                self.current_token()
            )))
        }
    }
    
    pub fn parse(&mut self) -> Result<Expr> {
        self.parse_expr()
    }
    
    fn parse_expr(&mut self) -> Result<Expr> {
        self.parse_let_expr()
    }
    
    fn parse_let_expr(&mut self) -> Result<Expr> {
        if self.current_token() == Token::Let {
            self.advance();
            
            let is_rec = if self.current_token() == Token::Rec {
                self.advance();
                true
            } else {
                false
            };
            
            let name = self.parse_ident()?;
            self.expect(Token::Equal)?;
            let value = Box::new(self.parse_or_expr()?);
            self.expect(Token::In)?;
            let body = Box::new(self.parse_expr()?);
            
            if is_rec {
                Ok(Expr::LetRec { name, value, body })
            } else {
                Ok(Expr::Let { name, value, body })
            }
        } else {
            self.parse_or_expr()
        }
    }
    
    fn parse_or_expr(&mut self) -> Result<Expr> {
        let mut expr = self.parse_and_expr()?;
        
        while self.current_token() == Token::Or {
            self.advance();
            let right = self.parse_and_expr()?;
            expr = Expr::BinOp {
                left: Box::new(expr),
                op: BinOp::Or,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }
    
    fn parse_and_expr(&mut self) -> Result<Expr> {
        let mut expr = self.parse_comparison()?;
        
        while self.current_token() == Token::And {
            self.advance();
            let right = self.parse_comparison()?;
            expr = Expr::BinOp {
                left: Box::new(expr),
                op: BinOp::And,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }
    
    fn parse_comparison(&mut self) -> Result<Expr> {
        let mut expr = self.parse_additive()?;
        
        loop {
            let op = match self.current_token() {
                Token::Equal => BinOp::Eq,
                Token::NotEqual => BinOp::Neq,
                Token::Less => BinOp::Lt,
                Token::LessEqual => BinOp::Lte,
                Token::Greater => BinOp::Gt,
                Token::GreaterEqual => BinOp::Gte,
                _ => break,
            };
            
            self.advance();
            let right = self.parse_additive()?;
            expr = Expr::BinOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }
    
    fn parse_additive(&mut self) -> Result<Expr> {
        let mut expr = self.parse_multiplicative()?;
        
        loop {
            let op = match self.current_token() {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            
            self.advance();
            let right = self.parse_multiplicative()?;
            expr = Expr::BinOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }
    
    fn parse_multiplicative(&mut self) -> Result<Expr> {
        let mut expr = self.parse_unary()?;
        
        loop {
            let op = match self.current_token() {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                Token::Percent => BinOp::Mod,
                _ => break,
            };
            
            self.advance();
            let right = self.parse_unary()?;
            expr = Expr::BinOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }
    
    fn parse_unary(&mut self) -> Result<Expr> {
        match self.current_token() {
            Token::Minus => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::UnaryOp {
                    op: UnaryOp::Neg,
                    expr: Box::new(expr),
                })
            }
            Token::Not => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::UnaryOp {
                    op: UnaryOp::Not,
                    expr: Box::new(expr),
                })
            }
            _ => self.parse_application(),
        }
    }
    
    fn parse_application(&mut self) -> Result<Expr> {
        let mut expr = self.parse_conditional()?;
        
        while matches!(self.current_token(), 
            Token::Ident(_) | Token::Int(_) | Token::Float(_) | Token::String(_) | 
            Token::Bool(_) | Token::LeftParen | Token::LeftBracket) {
            let arg = self.parse_conditional()?;
            expr = Expr::App {
                func: Box::new(expr),
                arg: Box::new(arg),
            };
        }
        
        Ok(expr)
    }
    
    fn parse_conditional(&mut self) -> Result<Expr> {
        if self.current_token() == Token::If {
            self.advance();
            let cond = Box::new(self.parse_expr()?);
            self.expect(Token::Then)?;
            let then_branch = Box::new(self.parse_expr()?);
            self.expect(Token::Else)?;
            let else_branch = Box::new(self.parse_expr()?);
            
            Ok(Expr::If {
                cond,
                then_branch,
                else_branch,
            })
        } else if self.current_token() == Token::Fun {
            self.advance();
            let param = self.parse_ident()?;
            self.expect(Token::Arrow)?;
            let body = Box::new(self.parse_expr()?);
            
            Ok(Expr::Lambda { param, body })
        } else if self.current_token() == Token::Match {
            self.advance();
            let expr = Box::new(self.parse_additive()?);
            self.expect(Token::With)?;
            
            let mut cases = Vec::new();
            loop {
                self.expect(Token::Pipe2)?;
                let pattern = self.parse_pattern()?;
                self.expect(Token::Arrow)?;
                let case_expr = self.parse_expr()?;
                cases.push((pattern, case_expr));
                
                if self.current_token() != Token::Pipe2 {
                    break;
                }
            }
            
            Ok(Expr::Match { expr, cases })
        } else {
            self.parse_primary()
        }
    }
    
    fn parse_primary(&mut self) -> Result<Expr> {
        match self.current_token() {
            Token::Int(n) => {
                let n = n;
                self.advance();
                Ok(Expr::Int(n))
            }
            Token::Float(f) => {
                let f = f;
                self.advance();
                Ok(Expr::Float(f))
            }
            Token::String(s) => {
                let s = s;
                self.advance();
                Ok(Expr::String(s))
            }
            Token::Bool(b) => {
                let b = b;
                self.advance();
                Ok(Expr::Bool(b))
            }
            Token::Ident(name) => {
                let name = name;
                self.advance();
                Ok(Expr::Var(name))
            }
            Token::LeftParen => {
                self.advance();
                
                if self.current_token() == Token::RightParen {
                    self.advance();
                    return Ok(Expr::Tuple(vec![]));
                }
                
                let expr = self.parse_expr()?;
                
                if self.current_token() == Token::Comma {
                    let mut elements = vec![expr];
                    while self.current_token() == Token::Comma {
                        self.advance();
                        if self.current_token() == Token::RightParen {
                            break;
                        }
                        elements.push(self.parse_expr()?);
                    }
                    self.expect(Token::RightParen)?;
                    Ok(Expr::Tuple(elements))
                } else {
                    self.expect(Token::RightParen)?;
                    Ok(expr)
                }
            }
            Token::LeftBracket => {
                self.advance();
                
                if self.current_token() == Token::RightBracket {
                    self.advance();
                    return Ok(Expr::List(vec![]));
                }
                
                let mut elements = vec![];
                loop {
                    elements.push(self.parse_expr()?);
                    if self.current_token() == Token::Semicolon {
                        self.advance();
                    } else {
                        break;
                    }
                }
                
                self.expect(Token::RightBracket)?;
                Ok(Expr::List(elements))
            }
            _ => Err(OcamlishError::ParseError(format!(
                "Unexpected token: {:?}",
                self.current_token()
            ))),
        }
    }
    
    fn parse_pattern(&mut self) -> Result<Pattern> {
        match self.current_token() {
            Token::Ident(name) => {
                let name = name;
                self.advance();
                if name == "_" {
                    Ok(Pattern::Wildcard)
                } else {
                    Ok(Pattern::Var(name))
                }
            }
            Token::Int(n) => {
                let n = n;
                self.advance();
                Ok(Pattern::Int(n))
            }
            Token::Bool(b) => {
                let b = b;
                self.advance();
                Ok(Pattern::Bool(b))
            }
            Token::LeftParen => {
                self.advance();
                let mut patterns = vec![];
                loop {
                    patterns.push(self.parse_pattern()?);
                    if self.current_token() == Token::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.expect(Token::RightParen)?;
                Ok(Pattern::Tuple(patterns))
            }
            Token::LeftBracket => {
                self.advance();
                let mut patterns = vec![];
                if self.current_token() != Token::RightBracket {
                    loop {
                        patterns.push(self.parse_pattern()?);
                        if self.current_token() == Token::Semicolon {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(Token::RightBracket)?;
                Ok(Pattern::List(patterns))
            }
            _ => Err(OcamlishError::ParseError(format!(
                "Unexpected token in pattern: {:?}",
                self.current_token()
            ))),
        }
    }
    
    fn parse_ident(&mut self) -> Result<String> {
        match self.current_token() {
            Token::Ident(name) => {
                let name = name;
                self.advance();
                Ok(name)
            }
            _ => Err(OcamlishError::ParseError("Expected identifier".to_string())),
        }
    }
}
