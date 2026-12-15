use std::env;
use crate::{parser, throw, slothvm::SlothProgram};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        throw::math_err("Usage: sloth <source file>");
        return;
    }
    match parser::parse(&args[1]) {
        Some(program) => {
            let result = parser::execute(Some(program));
            println!("Returned: {}", result);
        },
        None => (),
    }
}
