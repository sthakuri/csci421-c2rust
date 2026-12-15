use crate::{parser, throw, slothvm};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        throw::math_err("Usage: sloth <source file>");
    }
    let filename = &args[1];
    match parser::parse(filename) {
        Some(program) => {
            let result = slothvm::execute(Some(program));
            println!("Returned: {}", result);
            parser::free_program(Some(program));
        },
        None => (),
    }
}
