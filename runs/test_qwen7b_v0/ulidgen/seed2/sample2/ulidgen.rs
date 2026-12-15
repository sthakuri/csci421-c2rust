use std::env;
use std::io::{self, Write};
use std::process;

use crate::{ulidgen_r, ULID_LENGTH};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let argc = args.len() as i32;
    let argv = args.into_iter().skip(1).collect::<Vec<&str>>();

    let mut n = 1;
    let mut tflag = false;

    let mut optind = 1;
    while optind < argc {
        match &argv[optind - 1][..] {
            "-n" => {
                n = argv[optind].parse().map_err(|_| process::exit(1))?;
                optind += 2;
            },
            "-t" => {
                tflag = true;
                optind += 1;
            },
            _ => process::exit(1),
        }
    }

    if tflag {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mut handle = stdout.lock();

        for line in stdin.lines() {
            let mut ulid = ['\0'; ULID_LENGTH];
            ulidgen_r(&mut ulid);
            writeln!(handle, "{} {}", String::from_utf8_lossy(&ulid), line?)?;
        }
    } else {
        for _ in 0..n {
            let mut ulid = ['\0'; ULID_LENGTH];
            ulidgen_r(&mut ulid);
            println!("{}", String::from_utf8_lossy(&ulid));
        }
    }

    Ok(())
}
