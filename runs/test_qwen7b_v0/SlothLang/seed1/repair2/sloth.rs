use std::env;
use crate::{parser, throw, slothvm};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        throw::math_err("Usage: sloth <source file>");
    }

    let filename = &args[1];
    let program = parser::parse(filename).expect("Failed to parse program");

    let result = slothvm::execute(Some(program));
    println!("Returned: {}", result);
}
