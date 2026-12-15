To translate the given C code into safe, idiomatic Rust, we need to implement the logic of generating ULIDs in Rust without using any unsafe code. We will use the standard library for time and random number generation.

Here's the completed Rust code for both `ulid.rs` and `ulidgen.rs`.

### FILE: src/ulid.rs
```rust
// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use rand::{Rng, thread_rng};

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32_ALPHABET: &[char; 32] = &[
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
        'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K',
        'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'X',
        'Y', 'Z'
    ];

    // Clear the ulid buffer
    ulid.fill(' ');

    // Get current time in milliseconds since epoch
    let duration = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut t = duration.as_secs() * 1000 + u64::from(duration.subsec_millis());

    // Encode the timestamp
    for i in (0..10).rev() {
        ulid[i] = B32_ALPHABET[(t % 32) as usize];
        t /= 32;
    }

    // Check if the random part is the same and increment if necessary
    let mut same = true;
    for i in 10..ULID_LENGTH - 1 {
        if ulid[i] != ' ' {
            same = false;
            break;
        }
    }

    if same {
        // Increment random part in place
        let mut i = ULID_LENGTH - 2;
        while i >= 10 && ulid[i] == 'Z' {
            ulid[i] = '0';
            i -= 1;
        }

        if i < 10 {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_millis(1));
            ulidgen_r(ulid);
            return;
        }

        if let Some(idx) = B32_ALPHABET.iter().position(|&c| c == ulid[i]) {
            ulid[i] = B32_ALPHABET[idx + 1];
            return;
        }
    }

    // Generate random part
    let mut rng = thread_rng();
    let random_bytes: [u8; 16] = rng.gen();
    for i in 0..16 {
        ulid[i + 10] = B32_ALPHABET[random_bytes[i] as usize % 32];
    }

    ulid[ULID_LENGTH - 1] = '\0'; // Null terminator
}
```

### FILE: src/ulidgen.rs
```rust
// Import statements
use crate::{ulid};
use std::io::{self, BufRead, Write};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n: i64 = 1;
    let mut tflag = false;

    let mut args = argv.iter().skip(1).peekable();
    while let Some(&arg) = args.peek() {
        match arg {
            "-n" => {
                args.next(); // Skip "-n"
                if let Some(&next_arg) = args.peek() {
                    n = next_arg.parse().unwrap_or(1);
                    args.next(); // Skip the number
                }
            },
            "-t" => {
                tflag = true;
                args.next(); // Skip "-t"
            },
            _ => break,
        }
    }

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        let stdout = io::stdout();
        let mut writer = stdout.lock();
        let mut ulid = [' '; ulid::ULID_LENGTH];

        for line in handle.lines() {
            ulidgen::ulidgen_r(&mut ulid);
            writeln!(writer, "{}{}", ulid[..ulid.len()-1].iter().collect::<String>(), line.unwrap()).unwrap();
        }
    } else {
        for _ in 0..n {
            let mut ulid = [' '; ulid::ULID_LENGTH];
            ulidgen::ulidgen_r(&mut ulid);
            println!("{}", ulid[..ulid.len()-1].iter().collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        1
    } else {
        0
    }
}
```

This Rust code replicates the behavior of the original C code, generating ULIDs and handling command-line arguments as specified. It uses the `rand` crate for random number generation and the standard library for time management and I/O operations.