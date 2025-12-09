use std::fmt;

#[derive(Debug, Clone)]
pub enum OcamlishError {
    LexError(String),
    ParseError(String),
    TypeError(String),
    RuntimeError(String),
    NotFound(String),
}

impl fmt::Display for OcamlishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OcamlishError::LexError(msg) => write!(f, "Lexical error: {}", msg),
            OcamlishError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            OcamlishError::TypeError(msg) => write!(f, "Type error: {}", msg),
            OcamlishError::RuntimeError(msg) => write!(f, "Runtime error: {}", msg),
            OcamlishError::NotFound(msg) => write!(f, "Not found: {}", msg),
        }
    }
}

impl std::error::Error for OcamlishError {}

pub type Result<T> = std::result::Result<T, OcamlishError>;
