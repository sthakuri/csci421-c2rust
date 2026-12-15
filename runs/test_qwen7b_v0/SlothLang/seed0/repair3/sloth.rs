mod parser;
mod stack;
mod throw;

use crate::{parser, stack, throw, slothvm, throw::op_err};
use std::env;

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        std::process::exit(1);
    }
    let filename = &args[1];
    match parser::parse(filename) {
        Some(mut program) => {
            let result = parser::execute(&mut Some(program));
            println!("Returned: {}", result);
        }
        None => eprintln!("Failed to parse the program."),
    }
}
