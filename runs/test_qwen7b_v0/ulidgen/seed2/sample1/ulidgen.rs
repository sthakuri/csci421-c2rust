// Import statements
use crate::{ulid};
use std::env;

// Function Definitions
pub fn main() -> i32 {
    let args: Vec<String> = env::args().collect();
    let argc = args.len() as i32;
    let argv: Vec<&str> = args.into_iter().map(String::as_str).collect();

    ulid::main(argc, &argv)
}
