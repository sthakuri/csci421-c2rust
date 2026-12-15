// Import statements
use crate::{ulid};
use std::env;
use std::io::{self, BufRead, Write};
use std::str::FromStr;

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n = 1;
    let mut tflag = false;

    let args: Vec<String> = env::args().collect();
    let mut optind = 1;

    while optind < args.len() {
        match args[optind].as_str() {
            "-n" => {
                if optind + 1 < args.len() {
                    n = isize::from_str(&args[optind + 1]).unwrap_or(1) as long;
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
            ulidgen::ulidgen_r(&mut ulid);
            writeln!(stdout, "{} {}", ulid.iter().collect::<String>(), line.unwrap()).unwrap();
        }
    } else {
        for _ in 0..n {
            let mut ulid = [' '; ulid::ULID_LENGTH];
            ulidgen::ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().collect::<String>());
        }
    }

    if stdout.flush().is_err() {
        return 1;
    }

    0
}
