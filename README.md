# Ocamlish - An OCaml-Inspired Functional Programming Language Interpreter

A Rust implementation of an interpreted functional programming language inspired by OCaml. This project includes a complete lexer, parser, type system, and interpreter for a functional language with support for higher-order functions, pattern matching, and recursive definitions.

## Features

### Core Language Features
- **Literals**: Integers, floats, strings, and booleans
- **Arithmetic Operations**: `+`, `-`, `*`, `/`, `%`
- **Logical Operations**: `&&`, `||`, `not`
- **Comparisons**: `=`, `!=`, `<`, `<=`, `>`, `>=`
- **Lambda Functions**: `fun x -> expr` syntax for anonymous functions
- **Let Bindings**: `let name = value in body` for variable binding
- **Recursive Functions**: `let rec name = fun x -> ... in body` for recursion
- **Conditionals**: `if cond then a else b` expressions
- **Tuples**: `(1, 2, 3)` - immutable tuples of any size
- **Lists**: `[1; 2; 3]` - immutable lists with semicolon separator
- **Pattern Matching**: `match expr with | pattern -> result` (basic patterns)

### Language Components
1. **Lexer** (`src/lexer.rs`) - Tokenizes source code
   - Supports comments: `(* comment *)`
   - String escapes: `\n`, `\t`, `\\`, `\"`, `\'`
   - All keywords and operators

2. **Parser** (`src/parser.rs`) - Builds Abstract Syntax Tree (AST)
   - Recursive descent parser
   - Proper operator precedence and associativity
   - Pattern parsing for match expressions

3. **AST** (`src/ast.rs`) - Expression and pattern definitions
   - Binary operators, unary operators
   - Lambda, let bindings, pattern matching
   - Lists and tuples

4. **Interpreter** (`src/interpreter.rs`) - Evaluates expressions
   - Environment-based variable lookup
   - Closure support for first-class functions
   - Full pattern matching evaluation

5. **Value System** (`src/value.rs`) - Runtime values
   - Closures with captured environments
   - Immutable data structures
   - Type display formatting

6. **REPL** (`src/repl.rs`) - Interactive shell
   - Read-Eval-Print loop
   - Expression evaluation and result printing

## Building

```bash
cd ocamlish-rust
cargo build --release
```

## Running

### Interactive REPL
```bash
cargo run
```

### Example Expressions

**Basic Arithmetic:**
```
# 2 + 3 * 4
14

# 10 / 2
5
```

**Variables and Let Bindings:**
```
# let x = 5 in x + 10
15

# let a = 20 in let b = 30 in a * b
600
```

**Lambda Functions:**
```
# (fun x -> x * 2) 21
42

# (fun x -> fun y -> x + y) 3 4
7
```

**Lists:**
```
# [1; 2; 3]
[1; 2; 3]

# []
[]
```

**Tuples:**
```
# (1, 2, 3)
(1, 2, 3)

# ("hello", 42, true)
("hello", 42, true)
```

**Conditionals:**
```
# if 5 > 3 then 100 else 200
100

# if true && false then "yes" else "no"
"no"
```

**Recursive Functions:**
```
# let rec factorial = fun n -> if n = 0 then 1 else n * factorial (n - 1) in factorial 5
120

# let rec fibonacci = fun n -> if n <= 1 then n else fibonacci (n - 1) + fibonacci (n - 2) in fibonacci 10
55
```

**Pattern Matching (basic):**
```
# match 5 with | 5 -> "five" | _ -> "other"
"five"
```

## Type System

The interpreter uses a simple runtime type system:
- **Int**: 64-bit signed integers
- **Float**: 64-bit floating-point numbers
- **String**: UTF-8 text strings
- **Bool**: Boolean values (true/false)
- **Tuple**: Fixed-size tuples of heterogeneous values
- **List**: Variable-size homogeneous lists
- **Closure**: First-class functions with captured environments

## Project Structure

```
ocamlish-rust/
├── src/
│   ├── main.rs          # Entry point and REPL loop
│   ├── lexer.rs         # Tokenization
│   ├── parser.rs        # AST construction
│   ├── ast.rs           # AST definitions
│   ├── interpreter.rs   # Expression evaluation
│   ├── value.rs         # Runtime values and environments
│   ├── error.rs         # Error types
│   └── repl.rs          # Interactive shell
├── Cargo.toml
└── README.md
```

## Implementation Details

### Parsing Strategy
- Recursive descent parser with proper precedence handling
- Operators parsed in order: Let → Or → And → Comparison → Additive → Multiplicative → Unary → Application → Primary
- Application is left-associative for function calls

### Evaluation Strategy
- Call-by-value (strict evaluation)
- Environment chains for lexical scoping
- Reference-counted (`Rc`) and interior-mutability (`RefCell`) for shared environments

### Closure Implementation
- Closures capture their creation environment
- New scopes created for each function application
- Recursive functions enabled through shared environment references

## Future Enhancements

- [ ] Type inference and checking
- [ ] Module system
- [ ] Standard library functions
- [ ] Tail-call optimization
- [ ] Better error messages with line/column information
- [ ] Debugging/stepping support
- [ ] Compiled output (bytecode or native)
- [ ] More pattern matching features (guards, advanced patterns)
- [ ] Record types and algebraic data types
- [ ] Mutable references (ref cells)

## Limitations

- No type annotations (all type checking is at runtime)
- Limited pattern matching (only basic patterns supported)
- No tail-call optimization (stack can overflow on deep recursion)
- No module system
- Limited standard library
- Single-threaded evaluation

## Exit

Type `quit` in the REPL to exit the interpreter.

---

**Author**: GitHub Copilot  
**Language**: Rust  
**Edition**: 2021
