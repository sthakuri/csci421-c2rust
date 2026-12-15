To translate the given C project into safe Rust, we need to implement the functionality of generating ULIDs and handling command-line arguments. Below is the complete translation for both `ulid.rs` and `ulidgen.rs`.

### FILE: src/ulid.rs
```rust
// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use std::io;

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32_ALPHABET: &[char] = &[
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
        'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K',
        'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'X',
        'Y', 'Z'
    ];

    // Initialize the buffer for the ULID
    ulid.fill('0');
    let mut buf = &mut ulid[10..];

    // Get current time in milliseconds since the epoch
    let t = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards").as_millis() as u64;

    // Encode the timestamp
    let mut same = true;
    for i in (0..10).rev() {
        if ulid[i] != B32_ALPHABET[(t % 32) as usize] {
            ulid[i] = B32_ALPHABET[(t % 32) as usize];
            same = false;
        }
        t /= 32;
    }

    // If the timestamp part is unchanged, increment the random part
    if same {
        let mut i = 15;
        while i >= 0 && buf[i] == 'Z' {
            buf[i] = '0';
            i -= 1;
        }

        if i < 0 {
            // Restart with a small delay
            std::thread::sleep(std::time::Duration::from_micros(1234));
            ulidgen_r(ulid);
            return;
        }

        if let Some(pos) = B32_ALPHABET.iter().position(|&c| c == buf[i]) {
            buf[i] = B32_ALPHABET[pos + 1];
            return;
        }
        // Otherwise, randomize again
    }

    // Generate random bytes
    let mut rnd = [0u8; 16];
    if let Err(e) = getrandom::getrandom(&mut rnd) {
        eprintln!("Failed to generate random bytes: {}", e);
        std::process::exit(1);
    }

    // Encode the random bytes
    for i in 0..16 {
        buf[i] = B32_ALPHABET[(rnd[i] % 32) as usize];
    }
}
```

### FILE: src/ulidgen.rs
```rust
// Import statements
use crate::ulid::{ulidgen_r, ULID_LENGTH};
use std::io::{self, BufRead, Write};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n: u64 = 1;
    let mut tflag = false;

    let mut args = argv.iter().skip(1);
    while let Some(&arg) = args.next() {
        match arg {
            "-n" => {
                if let Some(&value) = args.next() {
                    n = value.parse().unwrap_or(1);
                }
            },
            "-t" => tflag = true,
            _ => {}
        }
    }

    let mut ulid = ['0'; ULID_LENGTH];

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        let stdout = io::stdout();
        let mut stdout_handle = stdout.lock();

        for line in handle.lines() {
            if let Ok(line) = line {
                ulidgen_r(&mut ulid);
                writeln!(stdout_handle, "{} {}", ulid.iter().collect::<String>(), line).unwrap_or_else(|_| std::process::exit(1));
            }
        }
    } else {
        for _ in 0..n {
            ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        return 1;
    }

    0
}
```

This Rust code replicates the functionality of the original C project while adhering to the constraints provided. It uses the `getrandom` crate for generating random bytes, which should be added to `Cargo.toml`:

```toml
[dependencies]
getrandom = "0.2"
```

This ensures that the ULID generation is safe and idiomatic in Rust.