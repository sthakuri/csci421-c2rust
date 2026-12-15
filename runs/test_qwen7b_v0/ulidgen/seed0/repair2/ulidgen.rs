// Import statements
use clap::{App, Arg, ArgMatches};
use crate::ulid;

// Function Declarations
pub fn main(_argc: i32, _argv: &[&str]) -> i32 {
    let matches = App::new("ulidgen")
        .version("1.0")
        .author("Leah Neukirchen <leah@vuxu.org>")
        .about("Generate or tag lines with ULID")
        .arg(
            Arg::with_name("count")
                .short('n')
                .long("count")
                .value_name("N")
                .help("generate N ULID (default: 1)")
                .takes_value(true),
        )
        .arg(
            Arg::with_name("tag")
                .short('t')
                .long("tag")
                .help("print each line of standard input prefixed with an ULID"),
        )
        .get_matches();

    let count = matches.value_of("count").and_then(|v| v.parse().ok()).unwrap_or(1);
    let tag = matches.is_present("tag");

    if tag {
        loop {
            let mut line = String::new();
            match std::io::stdin().read_line(&mut line) {
                Ok(_) => {
                    let mut ulid = ['\0'; ulid::ULID_LENGTH];
                    ulid::ulidgen_r(&mut ulid);
                    println!("{} {}", String::from_iter(ulid), line.trim_end());
                },
                Err(_) => break,
            }
        }
    } else {
        for _ in 0..count {
            let mut ulid = ['\0'; ulid::ULID_LENGTH];
            ulid::ulidgen_r(&mut ulid);
            println!("{}", String::from_iter(ulid));
        }
    }

    0
}
