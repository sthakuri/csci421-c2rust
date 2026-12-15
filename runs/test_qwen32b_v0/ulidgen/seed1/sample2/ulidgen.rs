// Import statements
use crate::{ulid};
use std::io::{self, BufRead, Write};
use std::env;

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut ulid = ['\0'; ulid::ULID_LENGTH];
    let mut n = 1;
    let mut tflag = false;

    // Parse command-line arguments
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

    if tflag {
        let stdin = io::stdin();
        let mut stdout = io::stdout().lock();
        let handle = stdin.lock();
        for line in handle.lines() {
            ulid::ulidgen_r(&mut ulid);
            writeln!(stdout, "{} {}", ulid.iter().take(26).collect::<String>(), line.unwrap()).unwrap();
        }
    } else {
        for _ in 0..n {
            ulid::ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().take(26).collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        return 1;
    }

    0
}
