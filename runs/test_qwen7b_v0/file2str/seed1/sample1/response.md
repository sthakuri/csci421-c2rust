### FILE: src/file2str.rs
```rust
use std::fs::File;
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;

/// Returns the string contents of the file at `path` and sets the file length in `len`.
/// Returns `None` on error.
pub fn file2strl(path: &str, len: &mut u32) -> Option<String> {
    let mut file = match File::open(path) {
        Err(_) => {
            eprintln!("Unable to open file {}", path);
            return None;
        }
        Ok(file) => file,
    };

    let metadata = match file.metadata() {
        Err(_) => {
            eprintln!("Unable to get metadata for file {}", path);
            return None;
        }
        Ok(metadata) => metadata,
    };

    let file_len = metadata.len();
    *len = file_len as u32;

    let mut contents = vec![0u8; file_len as usize];
    match file.read_exact(&mut contents) {
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {}
        Err(_) => {
            eprintln!("Read error");
            return None;
        }
        _ => (),
    }

    Some(String::from_utf8_lossy(&contents).into_owned())
}

/// Returns the string contents of the file at `path`, or `None` on error.
pub fn file2str(path: &str) -> Option<String> {
    let mut len = 0;
    file2strl(path, &mut len)
}
```