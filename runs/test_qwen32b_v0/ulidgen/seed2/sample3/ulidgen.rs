// Import statements
use crate::{ulid};
use std::io::{self, BufRead};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n = 1;
    let mut tflag = false;

    let mut args = argv.iter();
    args.next(); // Skip the program name
    while let Some(arg) = args.next() {
        match *arg {
            "-n" => {
                if let Some(next_arg) = args.next() {
                    n = next_arg.parse().unwrap_or(1);
                }
            },
            "-t" => tflag = true,
            _ => {}
        }
    }

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        let mut ulid = [' '; ulid::ULID_LENGTH];

        for line in handle.lines() {
            if let Ok(line) = line {
                ulidgen::ulidgen_r(&mut ulid);
                println!("{} {}", ulid.iter().collect::<String>(), line);
            }
        }
    } else {
        let mut ulid = [' '; ulid::ULID_LENGTH];
        for _ in 0..n {
            ulidgen::ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        return 1;
    }
    0
}
