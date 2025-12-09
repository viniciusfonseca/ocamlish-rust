use crate::ast::{Expr, BinOp, UnaryOp, Pattern};
use crate::value::{Value, Environment};
use crate::error::{OcamlishError, Result};
use std::rc::Rc;
use std::cell::RefCell;

pub struct Interpreter {
    env: Rc<RefCell<Environment>>,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            env: Rc::new(RefCell::new(Environment::new())),
        }
    }
    
    pub fn eval(&self, expr: &Expr) -> Result<Value> {
        self.eval_with_env(expr, self.env.clone())
    }
    
    fn eval_with_env(&self, expr: &Expr, env: Rc<RefCell<Environment>>) -> Result<Value> {
        match expr {
            Expr::Int(n) => Ok(Value::Int(*n)),
            Expr::Float(f) => Ok(Value::Float(*f)),
            Expr::String(s) => Ok(Value::String(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            
            Expr::Var(name) => {
                env.borrow()
                    .get(name)
                    .ok_or_else(|| OcamlishError::RuntimeError(format!("Undefined variable: {}", name)))
            }
            
            Expr::BinOp { left, op, right } => {
                let left_val = self.eval_with_env(left, env.clone())?;
                let right_val = self.eval_with_env(right, env)?;
                self.apply_binop(&left_val, op, &right_val)
            }
            
            Expr::UnaryOp { op, expr } => {
                let val = self.eval_with_env(expr, env)?;
                self.apply_unop(op, &val)
            }
            
            Expr::Lambda { param, body } => {
                Ok(Value::Closure {
                    param: param.clone(),
                    body: body.as_ref().clone(),
                    env: env.clone(),
                })
            }
            
            Expr::App { func, arg } => {
                let func_val = self.eval_with_env(func, env.clone())?;
                let arg_val = self.eval_with_env(arg, env.clone())?;
                
                match func_val {
                    Value::Closure { param, body, env: closure_env } => {
                        let mut new_env = Environment::with_parent(closure_env);
                        new_env.define(param, arg_val);
                        self.eval_with_env(&body, Rc::new(RefCell::new(new_env)))
                    }
                    _ => Err(OcamlishError::RuntimeError("Not a function".to_string())),
                }
            }
            
            Expr::Let { name, value, body } => {
                let val = self.eval_with_env(value, env.clone())?;
                let mut new_env = Environment::with_parent(env);
                new_env.define(name.clone(), val);
                self.eval_with_env(body, Rc::new(RefCell::new(new_env)))
            }
            
            Expr::LetRec { name, value, body } => {
                let new_env = Environment::with_parent(env.clone());
                let new_env_rc = Rc::new(RefCell::new(new_env));
                
                let val = self.eval_with_env(value, new_env_rc.clone())?;
                new_env_rc.borrow_mut().define(name.clone(), val);
                
                self.eval_with_env(body, new_env_rc)
            }
            
            Expr::If { cond, then_branch, else_branch } => {
                let cond_val = self.eval_with_env(cond, env.clone())?;
                match cond_val {
                    Value::Bool(true) => self.eval_with_env(then_branch, env),
                    Value::Bool(false) => self.eval_with_env(else_branch, env),
                    _ => Err(OcamlishError::RuntimeError("Condition must be boolean".to_string())),
                }
            }
            
            Expr::Tuple(exprs) => {
                let values: Result<Vec<_>> = exprs.iter()
                    .map(|e| self.eval_with_env(e, env.clone()))
                    .collect();
                Ok(Value::Tuple(values?))
            }
            
            Expr::List(exprs) => {
                let values: Result<Vec<_>> = exprs.iter()
                    .map(|e| self.eval_with_env(e, env.clone()))
                    .collect();
                Ok(Value::List(values?))
            }
            
            Expr::Cons { head, tail } => {
                let head_val = self.eval_with_env(head, env.clone())?;
                let tail_val = self.eval_with_env(tail, env)?;
                
                match tail_val {
                    Value::List(vals) => {
                        let mut result = vec![head_val];
                        result.extend(vals);
                        Ok(Value::List(result))
                    }
                    _ => Err(OcamlishError::RuntimeError("Tail must be a list".to_string())),
                }
            }
            
            Expr::Match { expr, cases } => {
                let val = self.eval_with_env(expr, env.clone())?;
                
                for (pattern, case_expr) in cases {
                    if let Ok(new_env) = self.match_pattern(pattern, &val, env.clone()) {
                        return self.eval_with_env(case_expr, new_env);
                    }
                }
                
                Err(OcamlishError::RuntimeError("No matching pattern".to_string()))
            }
        }
    }
    
    fn match_pattern(&self, pattern: &Pattern, value: &Value, env: Rc<RefCell<Environment>>) -> Result<Rc<RefCell<Environment>>> {
        match (pattern, value) {
            (Pattern::Wildcard, _) => Ok(env),
            
            (Pattern::Var(name), val) => {
                let mut new_env = Environment::with_parent(env);
                new_env.define(name.clone(), val.clone());
                Ok(Rc::new(RefCell::new(new_env)))
            }
            
            (Pattern::Int(n), Value::Int(m)) if n == m => Ok(env),
            (Pattern::Bool(b), Value::Bool(b2)) if b == b2 => Ok(env),
            
            (Pattern::Tuple(patterns), Value::Tuple(values)) if patterns.len() == values.len() => {
                let mut current_env = env;
                for (p, v) in patterns.iter().zip(values.iter()) {
                    current_env = self.match_pattern(p, v, current_env)?;
                }
                Ok(current_env)
            }
            
            (Pattern::List(patterns), Value::List(values)) if patterns.len() == values.len() => {
                let mut current_env = env;
                for (p, v) in patterns.iter().zip(values.iter()) {
                    current_env = self.match_pattern(p, v, current_env)?;
                }
                Ok(current_env)
            }
            
            _ => Err(OcamlishError::RuntimeError("Pattern does not match".to_string())),
        }
    }
    
    fn apply_binop(&self, left: &Value, op: &BinOp, right: &Value) -> Result<Value> {
        match (left, op, right) {
            (Value::Int(a), BinOp::Add, Value::Int(b)) => Ok(Value::Int(a + b)),
            (Value::Int(a), BinOp::Sub, Value::Int(b)) => Ok(Value::Int(a - b)),
            (Value::Int(a), BinOp::Mul, Value::Int(b)) => Ok(Value::Int(a * b)),
            (Value::Int(a), BinOp::Div, Value::Int(b)) => {
                if *b == 0 {
                    Err(OcamlishError::RuntimeError("Division by zero".to_string()))
                } else {
                    Ok(Value::Int(a / b))
                }
            }
            (Value::Int(a), BinOp::Mod, Value::Int(b)) => {
                if *b == 0 {
                    Err(OcamlishError::RuntimeError("Division by zero".to_string()))
                } else {
                    Ok(Value::Int(a % b))
                }
            }
            
            (Value::Float(a), BinOp::Add, Value::Float(b)) => Ok(Value::Float(a + b)),
            (Value::Float(a), BinOp::Sub, Value::Float(b)) => Ok(Value::Float(a - b)),
            (Value::Float(a), BinOp::Mul, Value::Float(b)) => Ok(Value::Float(a * b)),
            (Value::Float(a), BinOp::Div, Value::Float(b)) => Ok(Value::Float(a / b)),
            
            (Value::Int(a), BinOp::Add, Value::Float(b)) => Ok(Value::Float(*a as f64 + b)),
            (Value::Float(a), BinOp::Add, Value::Int(b)) => Ok(Value::Float(a + *b as f64)),
            (Value::Int(a), BinOp::Sub, Value::Float(b)) => Ok(Value::Float(*a as f64 - b)),
            (Value::Float(a), BinOp::Sub, Value::Int(b)) => Ok(Value::Float(a - *b as f64)),
            (Value::Int(a), BinOp::Mul, Value::Float(b)) => Ok(Value::Float(*a as f64 * b)),
            (Value::Float(a), BinOp::Mul, Value::Int(b)) => Ok(Value::Float(a * *b as f64)),
            (Value::Int(a), BinOp::Div, Value::Float(b)) => Ok(Value::Float(*a as f64 / b)),
            (Value::Float(a), BinOp::Div, Value::Int(b)) => Ok(Value::Float(a / *b as f64)),
            
            (Value::String(a), BinOp::Add, Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),
            
            (_, BinOp::Eq, _) => Ok(Value::Bool(self.values_equal(left, right))),
            (_, BinOp::Neq, _) => Ok(Value::Bool(!self.values_equal(left, right))),
            
            (Value::Int(a), BinOp::Lt, Value::Int(b)) => Ok(Value::Bool(a < b)),
            (Value::Int(a), BinOp::Lte, Value::Int(b)) => Ok(Value::Bool(a <= b)),
            (Value::Int(a), BinOp::Gt, Value::Int(b)) => Ok(Value::Bool(a > b)),
            (Value::Int(a), BinOp::Gte, Value::Int(b)) => Ok(Value::Bool(a >= b)),
            
            (Value::Float(a), BinOp::Lt, Value::Float(b)) => Ok(Value::Bool(a < b)),
            (Value::Float(a), BinOp::Lte, Value::Float(b)) => Ok(Value::Bool(a <= b)),
            (Value::Float(a), BinOp::Gt, Value::Float(b)) => Ok(Value::Bool(a > b)),
            (Value::Float(a), BinOp::Gte, Value::Float(b)) => Ok(Value::Bool(a >= b)),
            
            (Value::Bool(a), BinOp::And, Value::Bool(b)) => Ok(Value::Bool(*a && *b)),
            (Value::Bool(a), BinOp::Or, Value::Bool(b)) => Ok(Value::Bool(*a || *b)),
            
            _ => Err(OcamlishError::RuntimeError(format!(
                "Type error: cannot apply {:?} to {:?} and {:?}",
                op, left, right
            ))),
        }
    }
    
    fn apply_unop(&self, op: &UnaryOp, val: &Value) -> Result<Value> {
        match (op, val) {
            (UnaryOp::Neg, Value::Int(n)) => Ok(Value::Int(-n)),
            (UnaryOp::Neg, Value::Float(f)) => Ok(Value::Float(-f)),
            (UnaryOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
            _ => Err(OcamlishError::RuntimeError("Type error in unary operation".to_string())),
        }
    }
    
    fn values_equal(&self, left: &Value, right: &Value) -> bool {
        match (left, right) {
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Tuple(a), Value::Tuple(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| self.values_equal(x, y))
            }
            (Value::List(a), Value::List(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| self.values_equal(x, y))
            }
            _ => false,
        }
    }
}
