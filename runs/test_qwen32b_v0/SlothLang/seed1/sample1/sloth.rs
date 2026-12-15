use crate::{parser, throw, slothvm, stack};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let file_name = &args[1];
    let mut program = parser::parse(file_name).unwrap_or_else(|| {
        eprintln!("Failed to parse the program.");
        std::process::exit(1);
    });

    let result = slothvm::execute(&mut Some(program));
    println!("Returned: {}", result);
    // No need to call free_program as Rust handles memory automatically.
}
