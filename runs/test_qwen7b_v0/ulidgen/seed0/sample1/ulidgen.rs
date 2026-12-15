use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use std::io::{self, Write};

mod ulid;

pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let args: Vec<OsString> = argv.iter().map(OsStr::from_bytes).collect();
    let options = getopts::Options::new()
        .optopt("n", "", "generate N ULID (default: 1)", "N")
        .optflag("t", "", "print each line of standard input prefixed with an ULID");

    let matches = match options.parse(&args[1..]) {
        Ok(m) => m,
        Err(f) => {
            eprintln!("{}", f.to_string());
            exit(1);
        }
    };

    if matches.opt_present("t") {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).unwrap();

        let mut lines = buffer.lines();
        loop {
            let line = lines.next();
            if let Some(line) = line {
                let mut ulid = ['\0'; ulid::ULID_LENGTH];
                ulid::ulidgen_r(&mut ulid);
                println!("{} {}", String::from_utf8_lossy(&ulid), line);
            } else {
                break;
            }
        }
    } else {
        let n: u64 = matches.opt_get_default("n", 1).unwrap_or(1);
        for _ in 0..n {
            let mut ulid = ['\0'; ulid::ULID_LENGTH];
            ulid::ulidgen_r(&mut ulid);
            println!("{}", String::from_utf8_lossy(&ulid));
        }
    }

    0
}
