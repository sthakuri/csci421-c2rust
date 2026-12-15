// Import statements
use crate::{ulid};
use std::io::{self, BufRead, Write};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n: i64 = 1;
    let mut tflag = false;

    let mut args = argv.iter().skip(1).peekable();
    while let Some(&arg) = args.peek() {
        match arg {
            "-n" => {
                args.next(); // Skip "-n"
                if let Some(&next_arg) = args.peek() {
                    n = next_arg.parse().unwrap_or(1);
                    args.next(); // Skip the number
                }
            },
            "-t" => {
                tflag = true;
                args.next(); // Skip "-t"
            },
            _ => break,
        }
    }

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        let stdout = io::stdout();
        let mut writer = stdout.lock();
        let mut ulid = [' '; ulid::ULID_LENGTH];

        for line in handle.lines() {
            ulidgen::ulidgen_r(&mut ulid);
            writeln!(writer, "{}{}", ulid[..ulid.len()-1].iter().collect::<String>(), line.unwrap()).unwrap();
        }
    } else {
        for _ in 0..n {
            let mut ulid = [' '; ulid::ULID_LENGTH];
            ulidgen::ulidgen_r(&mut ulid);
            println!("{}", ulid[..ulid.len()-1].iter().collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        1
    } else {
        0
    }
}
