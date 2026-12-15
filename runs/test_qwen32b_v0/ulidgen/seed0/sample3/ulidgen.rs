// Import statements
use crate::{ulid};
use std::env;
use std::io::{self, BufRead};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n = 1;
    let mut tflag = false;

    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-n" => {
                if i + 1 < args.len() {
                    n = args[i + 1].parse().unwrap_or(1);
                    i += 1;
                }
            },
            "-t" => tflag = true,
            _ => {}
        }
        i += 1;
    }

    let mut ulid = ['\0'; ulid::ULID_LENGTH];

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        for line in handle.lines() {
            if let Ok(line) = line {
                ulid::ulidgen_r(&mut ulid);
                println!("{} {}", ulid.iter().take_while(|&&c| c != '\0').collect::<String>(), line);
            }
        }
    } else {
        for _ in 0..n {
            ulid::ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().take_while(|&&c| c != '\0').collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        1
    } else {
        0
    }
}
