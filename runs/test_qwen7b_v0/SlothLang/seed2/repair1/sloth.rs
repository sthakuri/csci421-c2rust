use std::env;
use crate::{parser, throw, slothvm, stack};

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    match parser::parse(&args[1]) {
        Some(program) => {
            let result = slothvm::execute(Some(program));
            println!("Returned: {}", result);
        }
        None => {
            eprintln!("Failed to parse program");
        }
    }
}
