pub mod ast;
pub mod checker;
pub mod codegen;
pub mod parser;
pub mod types;
pub mod visitor;

extern crate pest;

// pub use ast::{Expr, Stmt};
// pub use interpreter::{Interpreter, Val};
// pub use parser::parse;
//
// pub fn run(source: &str) -> Result<Val, String> {
//     let program = parse(source)?;
//     let mut interpreter = Interpreter::new();
//     interpreter.run(&program)
// }
