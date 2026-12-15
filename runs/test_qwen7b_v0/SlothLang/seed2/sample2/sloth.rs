use std::env;
use crate::parser;
use crate::slothvm::execute;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let filename = &args[1];
    match parser::parse(filename) {
        Some(program) => {
            let result = execute(&mut Some(program));
            println!("Returned: {}", result);
        },
        None => eprintln!("Failed to parse program"),
    }
}
