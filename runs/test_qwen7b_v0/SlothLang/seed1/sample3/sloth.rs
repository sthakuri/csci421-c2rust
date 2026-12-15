use std::env;
use crate::parser;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let filename = &args[1];
    if let Some(program) = parser::parse(filename) {
        let result = parser::execute(Some(program));
        println!("Returned: {}", result);
    } else {
        eprintln!("[ERROR] Failed to parse program.");
    }
}
