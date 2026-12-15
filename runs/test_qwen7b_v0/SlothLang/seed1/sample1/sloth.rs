use std::env;
use crate::{parser, throw, slothvm, stack};
use crate::slothvm::SlothProgram;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        println!("Usage: sloth <source file>");
        return;
    }
    let filename = &args[1];
    match parser::parse(filename) {
        Some(mut program) => {
            match stack::execute(&mut Some(program)) {
                Ok(result) => println!("Returned: {}", result),
                Err(e) => eprintln!("{}", e),
            }
        }
        None => eprintln!("Failed to parse program"),
    }
}
