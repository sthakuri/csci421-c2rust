// Import Statements
use crate::ulid;

// Function Definitions
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    extern crate getopts;
    use self::getopts::{Options, MatchedOption};

    let mut opts = Options::new();
    opts.optopt("n", "", "generate N ULIDs (default: 1)", "N");
    opts.optflag("t", "", "print each line of standard input prefixed with an ULID");

    let matches = match opts.parse(&argv[1..]) {
        Ok(m) => m,
        Err(f) => {
            eprintln!("{}", f.to_string());
            eprintln!("{}", opts.usage(&format!("usage: {} [options]", argv[0])));
            return 1;
        },
    };

    let n: isize = matches.opt_str("n").map_or(1, |n| n.parse().unwrap());
    let t_flag = matches.opt_present("t");

    let mut ulid = ['\0'; ulid::ULID_LENGTH];

    if t_flag {
        loop {
            ulidgen::ulidgen_r(&mut ulid);
            println!("{} {}", String::from_iter(ulid), read_line().unwrap());
        }
    } else {
        for _ in 0..n {
            ulidgen::ulidgen_r(&mut ulid);
            println!("{}", String::from_iter(ulid));
        }
    }

    0
}

fn read_line() -> Option<String> {
    let mut buffer = String::new();
    std::io::stdin().read_line(&mut buffer).ok()?;
    Some(buffer.trim_end().to_string())
}
