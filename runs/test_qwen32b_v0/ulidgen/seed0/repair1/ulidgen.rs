// Import statements
use crate::ulid;
use std::env;
use std::io::{self, BufRead, Write};

// Function Declarations
pub fn main(_argc: i32, _argv: &[&str]) -> i32 {
    let mut n = 1;
    let mut tflag = false;

    let args: Vec<String> = env::args().collect();
    let mut optind = 1;

    while optind < args.len() {
        match args[optind].as_str() {
            "-n" => {
                if optind + 1 < args.len() {
                    n = isize::from_str(&args[optind + 1]).unwrap_or(1) as i64;
                    optind += 2;
                } else {
                    eprintln!("Option -n requires an argument.");
                    return 1;
                }
            },
            "-t" => {
                tflag = true;
                optind += 1;
            },
            _ => {
                eprintln!("Unknown option: {}", args[optind]);
                return 1;
            }
        }
    }

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        let mut stdout = io::stdout().lock();
        for line in handle.lines() {
            let mut ulid = [' '; ulid::ULID_LENGTH];
            ulid::ulidgen_r(&mut ulid);
            writeln!(stdout, "{} {}", ulid.iter().collect::<String>(), line.unwrap()).unwrap();
        }
    } else {
        for _ in 0..n {
            let mut ulid = [' '; ulid::ULID_LENGTH];
            ulid::ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().collect::<String>());
        }
    }

    if stdout.flush().is_err() {
        return 1;
    }

    0
}
