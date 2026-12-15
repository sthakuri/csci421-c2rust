use crate::{parser, throw, slothvm, stack};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let file_name = &args[1];
    match parser::parse(file_name) {
        Some(mut program) => {
            let result = slothvm::execute(&mut Some(program));
            println!("Returned: {}", result);
        }
        None => {
            eprintln!("Failed to parse the file.");
        }
    }
}
