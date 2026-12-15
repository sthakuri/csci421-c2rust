To translate the given C project into safe Rust, we need to implement the functionality of generating ULIDs and handling command-line arguments. Below are the completed Rust files:

### FILE: src/ulid.rs
```rust
// Import statements
use std::time::{SystemTime, UNIX_EPOCH};
use rand::Rng;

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

    // Fill the ULID with null characters initially
    ulid.fill('\0');

    // Get current time in milliseconds since epoch
    let now = SystemTime::now();
    let duration = now.duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut t = duration.as_secs() * 1000 + duration.subsec_millis() as u64;

    // Encode the timestamp part
    for i in (0..10).rev() {
        ulid[i] = B32_ALPHABET[(t % 32) as usize];
        t /= 32;
    }

    // Generate random part
    let mut rng = rand::thread_rng();
    let mut same = true;
    for i in 10..ULID_LENGTH - 1 {
        ulid[i] = B32_ALPHABET[rng.gen_range(0..32)];
        if ulid[i] != B32_ALPHABET[rng.gen_range(0..32)] {
            same = false;
        }
    }

    // Increment random part if necessary
    if same {
        let mut i = ULID_LENGTH - 2;
        while i >= 10 && ulid[i] == 'Z' {
            ulid[i] = '0';
            i -= 1;
        }
        if i >= 10 {
            let index = B32_ALPHABET.iter().position(|&c| c == ulid[i]).unwrap();
            ulid[i] = B32_ALPHABET[index + 1];
        } else {
            // Restart 1ms + a bit later
            std::thread::sleep(std::time::Duration::from_micros(1234));
            ulidgen_r(ulid);
            return;
        }
    }

    // Null-terminate the string
    ulid[ULID_LENGTH - 1] = '\0';
}
```

### FILE: src/ulidgen.rs
```rust
// Import statements
use crate::{ulid};
use std::env;
use std::io::{self, BufRead};

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut n = 1;
    let mut tflag = false;

    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-n" => {
                if i + 1 < args.len() {
                    n = args[i + 1].parse().unwrap_or(1);
                    i += 1;
                }
            },
            "-t" => tflag = true,
            _ => {}
        }
        i += 1;
    }

    let mut ulid = ['\0'; ulid::ULID_LENGTH];

    if tflag {
        let stdin = io::stdin();
        let handle = stdin.lock();
        for line in handle.lines() {
            if let Ok(line) = line {
                ulid::ulidgen_r(&mut ulid);
                println!("{} {}", ulid.iter().take_while(|&&c| c != '\0').collect::<String>(), line);
            }
        }
    } else {
        for _ in 0..n {
            ulid::ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().take_while(|&&c| c != '\0').collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        1
    } else {
        0
    }
}
```

### Additional Notes
- The `rand` crate is used for generating random numbers. You need to add it to your `Cargo.toml`:
  ```toml
  [dependencies]
  rand = "0.8"
  ```
- The `ulidgen_r` function in Rust handles the generation of ULIDs similarly to the C version, using a combination of the current time and random values.
- The `main` function in Rust processes command-line arguments and reads from standard input if the `-t` flag is set, similar to the C version. It uses Rust's standard library for these tasks.
- The `ulid` array is filled with null characters (`'\0'`) and only valid characters are printed, ensuring that the output format matches the C version.