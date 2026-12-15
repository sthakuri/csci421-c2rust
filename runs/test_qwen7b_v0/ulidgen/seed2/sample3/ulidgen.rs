use std::env;
use std::io::{self, Write};
use crate::ulid;

pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut n = 1;
    let mut tflag = false;

    for arg in args {
        if arg.starts_with("-n") {
            n = arg.split('=').nth(1).and_then(|x| x.parse().ok()).unwrap_or(1);
        } else if arg == "-t" {
            tflag = true;
        }
    }

    if tflag {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).unwrap();
        let lines: Vec<&str> = buffer.trim_end().split('\n').collect();

        for line in lines {
            ulid::ulidgen_r(&mut [' '; ulid::ULID_LENGTH]);
            println!("{} {}", ulid::ulidgen_r(&mut [' '; ulid::ULID_LENGTH]), line);
        }
    } else {
        for _ in 0..n {
            ulid::ulidgen_r(&mut [' '; ulid::ULID_LENGTH]);
            println!("{}", ulid::ulidgen_r(&mut [' '; ulid::ULID_LENGTH]));
        }
    }

    0
}
