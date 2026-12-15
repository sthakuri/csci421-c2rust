// Import statements
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::str::FromStr;

// Function Definitions
pub fn main() -> i32 {
    let args: Vec<String> = env::args().collect();
    let argc = args.len() as i32;
    let argv: Vec<&str> = args.into_iter().map(|s| s.as_str()).collect();

    ulidgen(argc, &argv)
}

fn ulidgen(argc: i32, argv: &[&str]) -> i32 {
    let mut ulid = [' '; ULID_LENGTH];

    let mut n: i32 = 1;
    let mut tflag = false;

    let options = ["-n", "-t"];
    let long_options = [];
    let optind = unsafe { getopt_long(argc, argv.as_ptr() as *const *const i8, options.join("").as_str(), long_options.as_ptr(), std::ptr::null_mut()) };
    if optind > 0 {
        for i in optind..argc {
            match argv[i] {
                "-n" => {
                    n = i32::from_str(argv[i + 1]).unwrap_or(1);
                },
                "-t" => {
                    tflag = true;
                },
                _ => {}
            }
        }
    }

    if tflag {
        let stdin = io::stdin();
        let reader = stdin.lock();
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        for line in reader.lines() {
            ulidgen_r(&mut ulid);
            writeln!(writer, "{} {}", ulid.iter().collect::<String>(), line.unwrap()).unwrap();
        }
    } else {
        for _ in 0..n {
            ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().collect::<String>());
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_main() {
        // This is a simple test to ensure that the program runs without crashing.
        // More comprehensive testing would involve capturing output and comparing it to expected values.
        assert!(ulidgen(1, &["ulidgen"]) == 0);
    }
}
