```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

fn htole32(v: u32) -> u32 {
    if cfg!(target_endian = "big") {
        v.swap_bytes()
    } else {
        v
    }
}

pub fn murmurhash(key: &[u8], seed: u32) -> u32 {
    const C1: u32 = 0xcc9e2d51;
    const C2: u32 = 0x1b873593;
    const R1: u32 = 15;
    const R2: u32 = 13;
    const M: u32 = 5;
    const N: u32 = 0xe6546b64;

    let mut h: u32 = seed;
    let mut k: u32;
    let chunks_len = key.len() / 4;
    let chunks = key.chunks_exact(4).map(|chunk| {
        u32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
    }).collect::<Vec<u32>>();
    let tail = key[chunks_len * 4..].as_ref();

    for &chunk in chunks.iter() {
        k = htole32(chunk);
        k *= C1;
        k = (k.rotate_left(R1)) | (k.rotate_right(32 - R1));
        k *= C2;
        h ^= k;
        h = (h.rotate_left(R2)) | (h.rotate_right(32 - R2));
        h = h.wrapping_mul(M).wrapping_add(N);
    }

    k = 0;
    match tail.len() {
        3 => k |= (tail[2] as u32) << 16,
        2 => k |= (tail[1] as u32) << 8,
        1 => k |= tail[0] as u32,
        _ => {}
    }

    if !tail.is_empty() {
        k *= C1;
        k = (k.rotate_left(R1)) | (k.rotate_right(32 - R1));
        k *= C2;
        h ^= k;
    }

    h ^= key.len() as u32;
    h ^= h.rotate_right(16);
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h.rotate_right(13);
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h.rotate_right(16);

    h
}
```

### FILE: src/main.rs
```rust
use std::io::{self, Read};
use std::env;
use std::fmt::Write;
use std::process;

include!("../src/murmurhash.rs");

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut seed = Some(0);

    for arg in args.iter().skip(1) {
        if arg.starts_with("--seed=") {
            if let Some(value) = arg.strip_prefix("--seed=") {
                if let Ok(s) = value.parse::<u32>() {
                    seed = Some(s);
                } else {
                    eprintln!("Invalid seed value: {}", value);
                    process::exit(1);
                }
            }
        } else if arg == "-h" || arg == "--help" {
            println!("usage: murmur [--seed=<seed>]");
            process::exit(0);
        } else if arg == "-V" {
            println!("{}", MURMURHASH_VERSION);
            process::exit(0);
        } else {
            eprintln!("Unknown option: {}", arg);
            process::exit(1);
        }
    }

    let seed = seed.unwrap_or(0);

    if atty::is(atty::Stream::Stdin) {
        process::exit(1);
    }

    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let hash = murmurhash(input.as_bytes(), seed);
    println!("{}", hash);

    loop {
        print!("Enter key (or press Ctrl+D to quit): ");
        io::stdout().flush().unwrap();

        let mut buffer = String::new();
        match io::stdin().read_line(&mut buffer) {
            Ok(n) if n == 0 => break,
            Ok(_) => {
                let hash = murmurhash(buffer.trim().as_bytes(), seed);
                println!("{}", hash);
            },
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                process::exit(1);
            }
        }
    }
}
```

These Rust files provide implementations that closely match the behavior of the original C code, adhering to the specified rules and avoiding any unsafe operations.