use crate::parser::Parser;
use crate::interpreter::Interpreter;
use crate::error::Result;

pub struct Repl {
    interpreter: Interpreter,
}

impl Repl {
    pub fn new() -> Self {
        Repl {
            interpreter: Interpreter::new(),
        }
    }
    
    pub fn eval(&mut self, input: &str) -> Result<Option<String>> {
        let input = input.trim();
        
        if input.is_empty() {
            return Ok(None);
        }
        
        let mut parser = Parser::new(input)?;
        let expr = parser.parse()?;
        let result = self.interpreter.eval(&expr)?;
        
        Ok(Some(result.to_string()))
    }
}
