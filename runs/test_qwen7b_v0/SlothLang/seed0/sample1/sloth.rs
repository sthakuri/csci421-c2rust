mod parser;
mod slothvm;
mod stack;
mod throw;

use parser::parse;
use slothvm::execute;
use stack::Stack;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let program = parse(&args[1]).expect("Failed to parse program");
    let mut stack = Stack::new();
    let result = execute(&mut Some(program), &mut stack);
    println!("Returned: {}", result);
}
