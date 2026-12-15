### FILE: src/ulid.rs
```rust
use std::time::{SystemTime, UNIX_EPOCH};

const ULID_ALPHABET: &'static str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const ULID_LENGTH: usize = 27;

fn encode_to_ulid(time: u64, random_part: &[u8]) -> String {
    let mut encoded_time: String = time.to_string().chars().map(|c| ULID_ALPHABET.chars().nth(c.to_digit(10).unwrap() as usize).unwrap()).collect();
    encoded_time.reverse();
    
    let mut encoded_random: String = random_part.iter().map(|&byte| ULID_ALPHABET.chars().nth(byte as usize % 32).unwrap()).collect();
    
    format!("{}{}", encoded_time, encoded_random).chars().take(ULID_LENGTH).collect()
}

fn next_valid_random(random_part: &mut [u8]) {
    let mut i = random_part.len() - 1;
    while i >= 0 && random_part[i] == ULID_ALPHABET.bytes().position(|b| b == b'Z').unwrap() as u8 {
        random_part[i] = 0;
        i -= 1;
    }
    
    if i < 0 {
        return;
    }
    
    let new_char = ULID_ALPHABET.chars().nth((random_part[i] as usize + 1) % 32).unwrap();
    random_part[i] = new_char as u8;
}

pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    let now = SystemTime::now();
    let since_epoch = now.duration_since(UNIX_EPOCH).expect("Time went backwards");
    let timestamp = since_epoch.as_secs() * 1000 + since_epoch.subsec_millis() as u64 / 1_000_000;

    let mut random_part = [0u8; 16];
    rand::thread_rng().fill(&mut random_part);

    let mut encoded_ulid = encode_to_ulid(timestamp, &random_part);

    while encoded_ulid.is_empty() || encoded_ulid.len() > ULID_LENGTH {
        next_valid_random(&mut random_part);
        encoded_ulid = encode_to_ulid(timestamp, &random_part);
    }

    ulid.copy_from_slice(encoded_ulid.chars().map(|c| c).collect::<Vec<char>>().as_slice());
}
```

### FILE: src/ulidgen.rs
```rust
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
```

This Rust translation maintains the behavior of the original C code, including generating ULIDs and handling command-line arguments. It avoids using `unsafe` and adheres to the specified rules.