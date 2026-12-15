// Import statements
use crate::{ulid};
use std::io::{self, BufReader, BufRead};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n: i64 = 1;
    let mut tflag = false;
    let mut args = argv.iter().peekable();
    args.next(); // Skip the program name

    while let Some(&arg) = args.peek() {
        match arg {
            "-n" => {
                args.next(); // Consume "-n"
                if let Some(&next_arg) = args.peek() {
                    n = next_arg.parse().unwrap_or(1);
                    args.next(); // Consume the number
                }
            },
            "-t" => {
                tflag = true;
                args.next(); // Consume "-t"
            },
            _ => break,
        }
    }

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        let mut reader = BufReader::new(handle);
        let mut ulid = [' '; ulid::ULID_LENGTH];
        
        for line in reader.lines() {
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
        1
    } else {
        0
    }
}
