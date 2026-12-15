use std::ffi::OsString;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::process;

use crate::{ulidgen_r, ULID_LENGTH};

fn main() -> io::Result<()> {
    let args: Vec<OsString> = std::env::args_os().collect();
    let mut opts = clap::App::new("ulidgen")
        .version("1.0")
        .author("Leah Neukirchen <leah@vuxu.org>")
        .about("generate or tag lines with ULID")
        .arg(
            clap::Arg::with_name("count")
                .short('n')
                .value_name("N")
                .help("generate N ULID (default: 1)")
                .takes_value(true),
        )
        .arg(clap::Arg::with_name("tag").short('t').help("print each line of standard input prefixed with an ULID"));

    let matches = opts.get_matches_from(args);

    let mut n = matches.value_of("count").map_or(1, |s| s.parse::<usize>().expect("Invalid count"));
    let tflag = matches.is_present("tag");

    if tflag {
        let mut line = String::new();
        let mut stdout = io::stdout().lock();
        loop {
            match io::stdin().read_line(&mut line)? {
                0 => break,
                _ => {
                    let mut ulid = ['\0'; ULID_LENGTH];
                    ulidgen_r(&mut ulid);
                    writeln!(stdout, "{} {}", String::from_utf8_lossy(&ulid), line.trim_end())?;
                }
            }
            line.clear();
        }
    } else {
        let mut stdout = io::stdout().lock();
        for _ in 0..n {
            let mut ulid = ['\0'; ULID_LENGTH];
            ulidgen_r(&mut ulid);
            writeln!(stdout, "{}", String::from_utf8_lossy(&ulid))?;
        }
    }

    Ok(())
}
