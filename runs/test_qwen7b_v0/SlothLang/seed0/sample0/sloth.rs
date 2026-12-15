use crate::parser;
use std::env;

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        std::process::exit(1);
    }
    let filename = &args[1];
    let program = parser::parse(filename);
    let result = parser::execute(&mut program);
    println!("Returned: {}", result);
    parser::free_program(program);
}
