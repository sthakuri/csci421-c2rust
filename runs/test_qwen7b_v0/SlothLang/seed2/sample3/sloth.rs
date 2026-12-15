mod parser;
mod slothvm;
mod stack;
mod throw;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }
    let filename = &args[1];

    if let Some(program) = parser::parse(filename) {
        let result = slothvm::execute(Some(program));
        println!("Returned: {}", result);
    } else {
        eprintln!("Failed to parse program");
    }
}
