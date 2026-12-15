To translate the provided C code into safe, idiomatic Rust, we need to implement the functionality of generating a ULID in Rust without using `unsafe`. We'll also handle command-line arguments and input/output similarly to the original C code.

Here's the completed Rust code:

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

    // Initialize the buffer for the random part
    let mut rnd = [0u8; 16];

    // Fill the buffer with random bytes
    rand::thread_rng().fill(&mut rnd);

    // Get current time in milliseconds since the epoch
    let duration = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards");
    let mut t = duration.as_secs() * 1000 + u64::from(duration.subsec_millis());

    // Encode the timestamp part
    for i in (0..10).rev() {
        ulid[i] = B32_ALPHABET[(t % 32) as usize];
        t /= 32;
    }

    // Encode the random part
    for i in 0..16 {
        ulid[10 + i] = B32_ALPHABET[(rnd[i] % 32) as usize];
    }

    // Null terminator is not needed in Rust strings, but we set it for completeness
    ulid[26] = '\0';
}
```

### FILE: src/ulidgen.rs
```rust
// Import statements
use crate::{ulid};
use std::io::{self, BufRead, Write};
use std::env;

// Function Declarations
pub fn main(argc: i32, argv: &[&str]) -> i32 {
    let mut ulid = ['\0'; ulid::ULID_LENGTH];
    let mut n = 1;
    let mut tflag = false;

    // Parse command-line arguments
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

    if tflag {
        let stdin = io::stdin();
        let mut stdout = io::stdout().lock();
        let handle = stdin.lock();
        for line in handle.lines() {
            ulid::ulidgen_r(&mut ulid);
            writeln!(stdout, "{} {}", ulid.iter().take(26).collect::<String>(), line.unwrap()).unwrap();
        }
    } else {
        for _ in 0..n {
            ulid::ulidgen_r(&mut ulid);
            println!("{}", ulid.iter().take(26).collect::<String>());
        }
    }

    if io::stdout().flush().is_err() {
        return 1;
    }

    0
}
```

### Additional Notes:
- **Randomness**: We use the `rand` crate to generate random numbers. Make sure to add `rand = "0.8"` to your `Cargo.toml` dependencies.
- **Command-line Argument Parsing**: We use `std::env::args()` to parse command-line arguments, which is a common approach in Rust.
- **ULID Encoding**: The ULID is encoded into a fixed-size array of characters. The null terminator (`'\0'`) is not necessary for Rust strings but is set for consistency with the C code.
- **Error Handling**: Basic error handling is implemented, such as flushing `stdout` at the end of the program.