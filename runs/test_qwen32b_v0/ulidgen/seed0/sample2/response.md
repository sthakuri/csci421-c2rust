To translate the provided C code into safe Rust, we need to implement the `ulidgen_r` function in `ulid.rs` and the `main` function in `ulidgen.rs`. We'll use Rust's standard library to handle time, random number generation, and command-line arguments.

Here is the completed Rust code:

### FILE: src/ulid.rs
```rust
// Import statements
use std::char;
use std::time::{SystemTime, UNIX_EPOCH};

// Constants
pub const ULID_LENGTH: usize = 27;

// Function Declarations
pub fn ulidgen_r(ulid: &mut [char; ULID_LENGTH]) {
    static B32_ALPHABET: [char; 32] = [
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 
        'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 
        'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'X', 
        'Y', 'Z'
    ];

    let mut buf = &mut ulid[10..];
    let mut same = true;

    // Get current time in milliseconds since Unix epoch
    let t = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards").as_millis() as u64;

    for i in (0..10).rev() {
        if ulid[i] != B32_ALPHABET[(t % 32) as usize] {
            ulid[i] = B32_ALPHABET[(t % 32) as usize];
            same = false;
        }
        t /= 32;
    }

    if same {
        // Increment random part in place
        let mut i = 15;
        while i >= 0 && buf[i] == 'Z' {
            buf[i] = '0';
            i -= 1;
        }

        if i < 0 {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_micros(1234));
            ulidgen_r(ulid);
            return;
        }

        if let Some(s) = B32_ALPHABET.iter().position(|&c| c == buf[i]) {
            buf[i] = B32_ALPHABET[s + 1];
            return;
        }
        // Else randomize again when we found invalid chars
    }

    // Generate random bytes
    let mut rnd = [0u8; 16];
    getrandom::getrandom(&mut rnd).expect("Failed to generate random bytes");

    for i in 0..16 {
        buf[i] = B32_ALPHABET[(rnd[i] % 32) as usize];
    }

    ulid[26] = '\0'; // Null terminator
}

```

### FILE: src/ulidgen.rs
```rust
// Import statements
use std::env;
use std::io::{self, BufRead, Write};

use crate::ulid::{ulidgen_r, ULID_LENGTH};

// Function Declarations
pub fn main(_argc: i32, _argv: &[&str]) -> i32 {
    let args: Vec<String> = env::args().collect();
    let mut n = 1;
    let mut tflag = false;

    let mut iter = args.iter().peekable();
    iter.next(); // Skip the program name

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-n" => {
                if let Some(next_arg) = iter.next() {
                    n = next_arg.parse().unwrap_or(1);
                }
            },
            "-t" => tflag = true,
            _ => {}
        }
    }

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        let stdout = io::stdout();
        let mut stdout_handle = stdout.lock();

        for line in handle.lines() {
            let mut ulid = [' '; ULID_LENGTH];
            ulidgen_r(&mut ulid);
            let ulid_str: String = ulid.iter().take_while(|&&c| c != '\0').collect();
            writeln!(stdout_handle, "{} {}", ulid_str, line.unwrap()).unwrap();
        }
    } else {
        for _ in 0..n {
            let mut ulid = [' '; ULID_LENGTH];
            ulidgen_r(&mut ulid);
            let ulid_str: String = ulid.iter().take_while(|&&c| c != '\0').collect();
            println!("{}", ulid_str);
        }
    }

    if io::stdout().flush().is_err() {
        1
    } else {
        0
    }
}
```

This Rust code replicates the behavior of the provided C code. It uses the `getrandom` crate for generating random numbers, which you should add to your `Cargo.toml`:

```toml
[dependencies]
getrandom = "0.2"
```

The `ulidgen_r` function generates a ULID and writes it into the provided buffer, ensuring that the random part is incremented correctly if necessary. The `main` function handles command-line arguments and either prints a specified number of ULIDs or prefixes each line of standard input with a ULID.