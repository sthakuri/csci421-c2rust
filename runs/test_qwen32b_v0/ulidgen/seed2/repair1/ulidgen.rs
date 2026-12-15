// Import statements
use crate::{ulid};
use std::env;
use std::io::{self, BufRead, Write};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut ulid = ['\0'; ulid::ULID_LENGTH];

    let mut n = 1;
    let mut tflag = false;

    let mut args = argv.iter().skip(1); // Skip the program name

    while let Some(&arg) = args.next() {
        match arg {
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
        let stdout = io::stdout();
        let mut stdout_handle = stdout.lock();

        for line in handle.lines() {
            if let Ok(line) = line {
                ulid::ulidgen_r(&mut ulid);
                writeln!(stdout_handle, "{} {}", ulid[..26].iter().collect::<String>(), line).expect("Write failed");
            }
        }
    } else {
        for _ in 0..n {
            ulid::ulidgen_r(&mut ulid);
            println!("{}", ulid[..26].iter().collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        return 1;
    }

    0
}
