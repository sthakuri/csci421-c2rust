use crate::{parser, slothvm};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let filename = &args[1];
    if let Some(program) = parser::parse(filename) {
        let result = slothvm::execute(Some(program));
        println!("Returned: {}", result);
    }
}
