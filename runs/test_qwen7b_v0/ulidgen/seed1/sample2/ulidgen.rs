// Import statements
use super::ulid;
use std::env;
use std::io::{self, BufRead, Write};

// Function to parse command-line arguments
fn parse_args(args: &[&str]) -> (usize, bool) {
    let mut n = 1;
    let mut tflag = false;

    let opts = env::args().skip(1).collect::<Vec<String>>();
    for arg in opts {
        match arg.as_str() {
            "-n" => {
                if let Some(value) = args.iter().position(|&x| x == arg) {
                    if value + 1 < args.len() {
                        if let Ok(num) = args[value + 1].parse::<usize>() {
                            n = num;
                        }
                    }
                }
            },
            "-t" => tflag = true,
            _ => (),
        }
    }

    (n, tflag)
}

// Main function
pub fn main(_argc: i32, argv: &[&str]) -> i32 {
    let (n, tflag) = parse_args(argv);

    let mut ulid = ['\0'; ulid::ULID_LENGTH];

    if tflag {
        io::stdin().lock().lines().for_each(|line| {
            ulid::ulidgen_r(&mut ulid);
            println!("{} {}", String::from_utf8_lossy(&ulid), line.unwrap());
        });
    } else {
        for _ in 0..n {
            ulid::ulidgen_r(&mut ulid);
            println!("{}", String::from_utf8_lossy(&ulid));
        }
    }

    0
}
