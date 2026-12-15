extern crate ulid;

use std::env;
use std::io::{self, Write};

fn main(args: Vec<String>) -> io::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let mut options = Options::from_args(&args);

    if options.tflag {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mut reader = io::BufReader::new(stdin.lock());
        let mut writer = io::BufWriter::new(stdout.lock());

        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    let mut ulid = ['0'; ulid::ULID_LENGTH];
                    ulid::ulidgen_r(&mut ulid);
                    writeln!(writer, "{} {}", String::from_iter(ulid), line.trim())?;
                }
            }
        }
    } else {
        for _ in 0..options.n {
            let mut ulid = ['0'; ulid::ULID_LENGTH];
            ulid::ulidgen_r(&mut ulid);
            println!("{}", String::from_iter(ulid));
        }
    }

    Ok(())
}

struct Options {
    n: u64,
    tflag: bool,
}

impl Options {
    fn from_args(args: &[String]) -> Self {
        let mut options = Options { n: 1, tflag: false };
        let mut iter = args.iter().skip(1);

        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "-n" => {
                    if let Some(next_arg) = iter.next() {
                        if let Ok(n) = next_arg.parse::<u64>() {
                            options.n = n;
                        }
                    }
                }
                "-t" => options.tflag = true,
                _ => (),
            }
        }

        options
    }
}
