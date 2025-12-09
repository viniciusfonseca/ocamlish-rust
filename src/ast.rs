use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    // Literals
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    
    // Variables
    Var(String),
    
    // Binary operations
    BinOp {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
    },
    
    // Unary operations
    UnaryOp {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    
    // Function application
    App {
        func: Box<Expr>,
        arg: Box<Expr>,
    },
    
    // Lambda function
    Lambda {
        param: String,
        body: Box<Expr>,
    },
    
    // Let binding
    Let {
        name: String,
        value: Box<Expr>,
        body: Box<Expr>,
    },
    
    // Let rec binding
    LetRec {
        name: String,
        value: Box<Expr>,
        body: Box<Expr>,
    },
    
    // Conditional
    If {
        cond: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Box<Expr>,
    },
    
    // Tuple
    Tuple(Vec<Expr>),
    
    // List
    List(Vec<Expr>),
    
    // Cons
    Cons {
        head: Box<Expr>,
        tail: Box<Expr>,
    },
    
    // Pattern matching
    Match {
        expr: Box<Expr>,
        cases: Vec<(Pattern, Expr)>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Var(String),
    Int(i64),
    Bool(bool),
    Tuple(Vec<Pattern>),
    List(Vec<Pattern>),
    Cons {
        head: Box<Pattern>,
        tail: Box<Pattern>,
    },
    Wildcard,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
}

impl fmt::Display for BinOp {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BinOp::Add => write!(f, "+"),
            BinOp::Sub => write!(f, "-"),
            BinOp::Mul => write!(f, "*"),
            BinOp::Div => write!(f, "/"),
            BinOp::Mod => write!(f, "%"),
            BinOp::Eq => write!(f, "="),
            BinOp::Neq => write!(f, "!="),
            BinOp::Lt => write!(f, "<"),
            BinOp::Lte => write!(f, "<="),
            BinOp::Gt => write!(f, ">"),
            BinOp::Gte => write!(f, ">="),
            BinOp::And => write!(f, "&&"),
            BinOp::Or => write!(f, "||"),
        }
    }
}
