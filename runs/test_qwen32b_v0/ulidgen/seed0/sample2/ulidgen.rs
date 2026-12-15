// Import statements
use std::env;
use std::io::{self, BufRead, Write};

use crate::ulid::{ulidgen_r, ULID_LENGTH};

// Function Declarations
pub fn main(_argc: i32, _argv: &[&str]) -> i32 {
    let args: Vec<String> = env::args().collect();
    let mut n = 1;
    let mut tflag = false;

    let mut iter = args.iter().peekable();
    iter.next(); // Skip the program name

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-n" => {
                if let Some(next_arg) = iter.next() {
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
            let mut ulid = [' '; ULID_LENGTH];
            ulidgen_r(&mut ulid);
            let ulid_str: String = ulid.iter().take_while(|&&c| c != '\0').collect();
            writeln!(stdout_handle, "{} {}", ulid_str, line.unwrap()).unwrap();
        }
    } else {
        for _ in 0..n {
            let mut ulid = [' '; ULID_LENGTH];
            ulidgen_r(&mut ulid);
            let ulid_str: String = ulid.iter().take_while(|&&c| c != '\0').collect();
            println!("{}", ulid_str);
        }
    }

    if io::stdout().flush().is_err() {
        1
    } else {
        0
    }
}
