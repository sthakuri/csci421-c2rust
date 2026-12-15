use std::env;
use crate::{parser, throw, slothvm, stack};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        std::process::exit(1);
    }
    let filename = &args[1];
    let program = parser::parse(filename);
    if let Some(program) = program {
        let result = slothvm::execute(&mut Some(program));
        println!("Returned: {}", result);
    } else {
        eprintln!("Failed to parse program");
        std::process::exit(1);
    }
}
