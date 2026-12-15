### FILE: src/file2str.rs

```rust
use std::fs::File;
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;

/// Returns the string contents of the file at `path` and sets the file length in `len`.
/// Returns `None` on error.
pub fn file2strl(path: &str, len: &mut u32) -> Option<String> {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("Unable to open file {}", path);
            return None;
        }
    };

    let metadata = match file.metadata() {
        Ok(m) => m,
        Err(_) => {
            eprintln!("Unable to get metadata for file {}", path);
            return None;
        }
    };

    let file_len = metadata.len();
    *len = file_len as u32;

    let mut contents = vec![0; file_len as usize];
    match file.read_exact(&mut contents) {
        Ok(_) => {}
        Err(_) => {
            eprintln!("Read error");
            return None;
        }
    }

    String::from_utf8_lossy(&contents).into_owned().into()
}

/// Returns the string contents of the file at `path`, or `None` on error.
pub fn file2str(path: &str) -> Option<String> {
    let mut len = 0;
    file2strl(path, &mut len)
}
```

This Rust code translates the behavior of the provided C code into idiomatic Rust, ensuring safety without using `unsafe`. It handles file operations and error reporting as specified.