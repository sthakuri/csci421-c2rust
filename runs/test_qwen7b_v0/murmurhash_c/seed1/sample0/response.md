### FILE: src/murmurhash.rs
```rust
pub const MURMURHASH_VERSION: &str = "0.2.0";
pub const MURMURHASH_HAS_HTOLE32: usize = 1;

fn htole32(v: u32) -> u32 {
    #[cfg(target_endian = "big")]
    {
        v.swap_bytes()
    }
    #[cfg(target_endian = "little")]
    {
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

    let mut h = seed;
    let mut k: u32 = 0;

    let len = key.len();
    let l = len / 4;

    let chunks = unsafe { (key.as_ptr() as *const u32).add(l) };
    let tail = unsafe { key.as_ptr().add(len - len % 4) };

    for i in 0..l {
        k = unsafe { chunks.offset(-(i as isize + 1)).read_unaligned() };
        k = k.wrapping_mul(C1);
        k = k.rotate_left(R1).wrapping_add(k);
        k = k.wrapping_mul(C2);

        h ^= k;
        h = h.rotate_left(R2).wrapping_add(h);
        h = h.wrapping_mul(M).wrapping_add(N);
    }

    k = 0;

    match len % 4 {
        3 => {
            k |= unsafe { tail.add(2).read_unaligned() as u32 } << 16;
        },
        2 => {
            k |= unsafe { tail.add(1).read_unaligned() as u32 } << 8;
        },
        1 => {
            k |= unsafe { tail.read_unaligned() as u32 };
        },
        _ => {}
    }

    k = k.wrapping_mul(C1);
    k = k.rotate_left(R1).wrapping_add(k);
    k = k.wrapping_mul(C2);
    h ^= k;

    h ^= len as u32;

    h = h ^ (h >> 16);
    h = h.wrapping_mul(0x85ebca6b);
    h = h ^ (h >> 13);
    h = h.wrapping_mul(0xc2b2ae35);
    h = h ^ (h >> 16);

    h
}
```

### FILE: src/main.rs
```rust
mod murmurhash;

use std::env;
use std::io::{self, BufRead};
use std::process;

const HELP_MESSAGE: &str = "
options:

  --seed=[seed]  hash seed (optional)";

fn usage() {
    eprintln!("usage: murmur [-hV] [options]");
}

fn help() {
    eprintln!("{}", HELP_MESSAGE);
}

fn read_stdin() -> Option<String> {
    let mut input = String::new();
    io::stdin().lock().read_line(&mut input).ok()?;
    Some(input.trim().to_string())
}

fn main() {
    let args: Vec<_> = env::args().collect();

    let mut seed = "0".to_string();
    let mut stdin_mode = false;

    for arg in args.iter().skip(1) {
        if arg.starts_with("--seed=") {
            seed = arg.split('=').nth(1).unwrap_or("").to_string();
        } else if arg == "-h" || arg == "--help" {
            usage();
            help();
            process::exit(0);
        } else if arg == "-V" || arg == "--version" {
            println!("{}", murmurhash::MURMURHASH_VERSION);
            process::exit(0);
        } else {
            usage();
            eprintln!("Unknown option: `{}`", arg);
            process::exit(1);
        }
    }

    if !std::io::stdin().isatty() {
        stdin_mode = true;
    }

    let seed_value: u32 = seed.parse().expect("Invalid seed value");

    let mut buffer = String::new();

    if stdin_mode {
        loop {
            buffer.clear();
            match io::stdin().lines().next() {
                Some(Ok(line)) => {
                    if line.is_empty() {
                        break;
                    }
                    buffer.push_str(&line);
                    buffer.push('\n');
                },
                _ => break,
            }
            let hash = murmurhash::murmurhash(buffer.as_bytes(), seed_value);
            println!("{:x}", hash);
        }
    } else {
        let input = read_stdin().unwrap_or_else(|| "".to_string());
        let hash = murmurhash::murmurhash(input.as_bytes(), seed_value);
        println!("{:x}", hash);
    }
}
```

### FILE: src/example.rs
```rust
mod murmurhash;

fn main() {
    let seed: u32 = 0;
    let key = b"kinkajou"; // 0xb6d99cf8
    let hash = murmurhash::murmurhash(key, seed);
    println!("murmurhash({:?}) = {:x}", key, hash);
}
```