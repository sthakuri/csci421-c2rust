// Import statements
use crate::{ulid};
use std::io::{self, BufRead, Write};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n: i32 = 1;
    let mut tflag = false;

    let mut args = argv.iter().peekable();
    while args.peek().is_some() {
        match args.next().unwrap() {
            &"-n" => {
                if let Some(next_arg) = args.next() {
                    n = next_arg.parse().unwrap_or(1);
                }
            },
            &"-t" => tflag = true,
            _ => {}
        }
    }

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        for line in handle.lines() {
            let mut ulid = [' '; ulid::ULID_LENGTH];
            ulid::ulidgen_r(&mut ulid);
            let ulid_str: String = ulid.iter().take_while(|&&c| c != '\0').collect();
            println!("{} {}", ulid_str, line.unwrap());
        }
    } else {
        for _ in 0..n {
            let mut ulid = [' '; ulid::ULID_LENGTH];
            ulid::ulidgen_r(&mut ulid);
            let ulid_str: String = ulid.iter().take_while(|&&c| c != '\0').collect();
            println!("{}", ulid_str);
        }
    }

    if io::stdout().flush().is_err() {
        return 1;
    }
    0
}
