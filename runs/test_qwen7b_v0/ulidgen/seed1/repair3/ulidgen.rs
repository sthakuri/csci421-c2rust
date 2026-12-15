// Import statements
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use crate::{ulidgen_r, ULID_LENGTH};
use std::io::{self, Write};
use rand::Rng;
use std::time::{SystemTime, UNIX_EPOCH};

// Function Declarations
fn main(_argc: isize, argv: Vec<OsString>) -> isize {
    let args: Vec<String> = argv.iter().map(|os| os.to_string_lossy().into_owned()).collect();

    let mut n: usize = 1;
    let mut tflag = false;

    let options = ["-n", "-t"];
    for arg in args.iter().skip(1) {
        if options.contains(&arg.as_str()) {
            match arg.as_str() {
                "-n" => {
                    if let Some(value) = args.get(args.iter().position(|x| x == arg).unwrap() + 1) {
                        if let Ok(num) = value.parse::<usize>() {
                            n = num;
                        } else {
                            eprintln!("Invalid number format for '-n'");
                            exit(1);
                        }
                    } else {
                        eprintln!("Missing argument for '-n'");
                        exit(1);
                    }
                },
                "-t" => tflag = true,
                _ => {}
            }
        }
    }

    if tflag {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mut stdout_lock = stdout.lock();

        for line in stdin.lines() {
            let mut ulid = ['0'; ULID_LENGTH];
            ulidgen_r(&mut ulid);
            writeln!(stdout_lock, "{} {}", String::from_iter(ulid), line.unwrap()).unwrap();
        }
    } else {
        let mut ulid = ['0'; ULID_LENGTH];
        for _ in 0..n {
            ulidgen_r(&mut ulid);
            println!("{}", String::from_iter(ulid));
        }
    }

    0
}
