// Import statements
use std::io::{self, BufRead};
use crate::ulid::{ulidgen_r, ULID_LENGTH};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut ulid = [' '; ULID_LENGTH];

    let mut n = 1;
    let mut tflag = false;

    let mut args = argv.iter().skip(1).peekable();
    while let Some(&arg) = args.peek() {
        match arg {
            "-n" => {
                if let Some(&next_arg) = args.nth(1) {
                    n = next_arg.parse().unwrap_or(1);
                }
            },
            "-t" => {
                tflag = true;
                args.next(); // consume -t
            },
            _ => {
                eprintln!("Usage: ulidgen [-n N | -t]");
                return 1;
            }
        }
    }

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        for line in handle.lines() {
            if let Ok(line) = line {
                ulidgen_r(&mut ulid);
                println!("{} {}", &ulid[..26], line);
            }
        }
    } else {
        for _ in 0..n {
            ulidgen_r(&mut ulid);
            println!("{}", &ulid[..26]);
        }
    }

    0
}
