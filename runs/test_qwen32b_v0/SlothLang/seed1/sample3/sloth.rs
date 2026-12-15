use crate::{parser, throw, slothvm};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let file_name = &args[1];
    if let Some(mut program) = parser::parse(file_name) {
        let result = slothvm::execute(&mut Some(program));
        println!("Returned: {}", result);
    } else {
        eprintln!("[ERROR] Failed to parse the program.");
    }
}
