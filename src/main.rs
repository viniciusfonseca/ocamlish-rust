mod lexer;
mod parser;
mod ast;
mod interpreter;
mod repl;
mod value;
mod error;

use std::io::{self, Write};
use repl::Repl;

fn main() {
    let mut repl = Repl::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    
    println!("Ocamlish v0.1.0 - A functional programming language inspired by OCaml");
    println!("Type 'quit' to exit");
    
    loop {
        print!("# ");
        let _ = stdout.flush();
        
        let mut line = String::new();
        if stdin.read_line(&mut line).is_err() || line.trim() == "quit" {
            println!("Goodbye!");
            break;
        }
        
        if line.trim().is_empty() {
            continue;
        }
        
        match repl.eval(&line) {
            Ok(Some(result)) => println!("{}", result),
            Ok(None) => {},
            Err(e) => eprintln!("Error: {}", e),
        }
    }
}

