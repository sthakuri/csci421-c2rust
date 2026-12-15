use crate::{parser, throw, slothvm};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let file_name = &args[1];
    let mut program = match parser::parse(file_name) {
        Some(p) => p,
        None => return,
    };

    let result = slothvm::execute(&mut Some(program));
    println!("Returned: {}", result);
    // No need to explicitly free the program as Rust handles memory management.
}
