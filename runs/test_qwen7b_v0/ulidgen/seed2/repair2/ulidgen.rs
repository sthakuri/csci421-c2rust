// Import statements
use std::env;
use crate::ulid;
use clap::{App, Arg};

// Function Declarations
pub fn main() -> i32 {
    let args: Vec<String> = env::args().collect();
    let mut n = 1;
    let mut tflag = false;

    let matches = App::new("ulidgen")
        .version("1.0")
        .author("Leah Neukirchen <leah@vuxu.org>")
        .about("Generate or tag lines with ULID")
        .arg(
            Arg::with_name("n")
                .short('n')
                .value_name("N")
                .help("Generate N ULID (default: 1)")
                .takes_value(true),
        )
        .arg(
            Arg::with_name("t")
                .short('t')
                .help("Print each line of standard input prefixed with an ULID"),
        )
        .get_matches();

    if let Some(n_str) = matches.value_of("n") {
        n = n_str.parse().unwrap();
    }

    if matches.is_present("t") {
        tflag = true;
    }

    if tflag {
        loop {
            let mut line = String::new();
            match std::io::stdin().read_line(&mut line) {
                Ok(_) => {
                    let mut ulid = ['\0'; ulid::ULID_LENGTH];
                    ulidgen::ulidgen_r(&mut ulid);
                    println!("{} {}", String::from_iter(ulid), line.trim());
                }
                Err(_) => break,
            }
        }
    } else {
        for _ in 0..n {
            let mut ulid = ['\0'; ulid::ULID_LENGTH];
            ulidgen::ulidgen_r(&mut ulid);
            println!("{}", String::from_iter(ulid));
        }
    }

    0
}
