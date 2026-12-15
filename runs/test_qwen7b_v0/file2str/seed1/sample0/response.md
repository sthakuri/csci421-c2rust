### FILE: src/file2str.rs
```rust
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// Returns the string contents of the file at `path` and sets the file length in `len`.
/// Returns `None` on error.
pub fn file2strl(path: &str, len: &mut u32) -> Option<String> {
    let path = Path::new(path);
    match File::open(&path) {
        Err(_) => {
            eprintln!("Unable to open file {}", path.display());
            None
        },
        Ok(mut file) => {
            let mut contents = Vec::new();
            match file.read_to_end(&mut contents) {
                Err(_) => {
                    eprintln!("Read error");
                    None
                },
                Ok(size) => {
                    *len = size as u32;
                    Some(String::from_utf8_lossy(&contents).to_string())
                },
            }
        },
    }
}

/// Returns the string contents of the file at `path`, or `None` on error.
pub fn file2str(path: &str) -> Option<String> {
    file2strl(path, &mut 0)
}
```