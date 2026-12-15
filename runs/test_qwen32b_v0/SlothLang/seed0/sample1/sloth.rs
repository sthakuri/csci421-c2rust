use crate::{parser, throw, slothvm, stack};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        process::exit(1);
    }

    let file_name = &args[1];
    let mut program = parser::parse(file_name).unwrap_or_else(|| {
        process::exit(1);
    });

    let result = slothvm::execute(&mut Some(program));
    println!("Returned: {}", result);
    // `program` goes out of scope here and is automatically freed
}
