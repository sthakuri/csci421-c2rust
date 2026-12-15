// Import statements
use crate::ulid::{ulidgen_r, ULID_LENGTH};
use std::io::{self, BufRead, Write};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n: u64 = 1;
    let mut tflag = false;

    let mut args = argv.iter().skip(1);
    while let Some(&arg) = args.next() {
        match arg {
            "-n" => {
                if let Some(&value) = args.next() {
                    n = value.parse().unwrap_or(1);
                }
            },
            "-t" => tflag = true,
            _ => {}
        }
    }

    let mut ulid = ['0'; ULID_LENGTH];

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        let stdout = io::stdout();
        let mut stdout_handle = stdout.lock();

        for line in handle.lines() {
            if let Ok(line) = line {
                ulidgen_r(&mut ulid);
                writeln!(stdout_handle, "{} {}", ulid.iter().collect::<String>(), line).unwrap_or_else(|_| std::process::exit(1));
            }
        }
    } else {
        for _ in 0..n {
            ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        return 1;
    }

    0
}
