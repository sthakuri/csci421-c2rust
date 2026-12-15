### FILE: src/file2str.rs

```rust
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// Returns the string contents of the file at `path` and sets the file length in `len`.
/// Returns `None` on error.
pub fn file2strl(path: &str, len: &mut u32) -> Option<String> {
    let path = Path::new(path);
    let mut file = match File::open(&path) {
        Ok(file) => file,
        Err(_) => {
            eprintln!("Unable to open file {}", path.display());
            return None;
        }
    };

    let metadata = match file.metadata() {
        Ok(metadata) => metadata,
        Err(_) => {
            eprintln!("Unable to get metadata for file {}", path.display());
            return None;
        }
    };

    let file_len = metadata.len();
    *len = file_len as u32;

    let mut contents = vec![0; file_len as usize];
    match file.read_exact(&mut contents) {
        Ok(_) => Some(String::from_utf8_lossy(&contents).into_owned()),
        Err(_) => {
            eprintln!("Read error");
            None
        }
    }
}

/// Returns the string contents of the file at `path`, or `None` on error.
pub fn file2str(path: &str) -> Option<String> {
    let mut len = 0u32;
    file2strl(path, &mut len)
}
```