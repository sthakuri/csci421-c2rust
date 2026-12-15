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
            eprintln!("Unable to open file {:?}", path);
            return None;
        }
    };

    let metadata = match file.metadata() {
        Ok(metadata) => metadata,
        Err(_) => {
            eprintln!("Unable to get metadata for file {:?}", path);
            return None;
        }
    };

    let mut contents = String::with_capacity(metadata.len() as usize);
    match file.read_to_string(&mut contents) {
        Ok(bytes_read) => {
            *len = bytes_read as u32 + 1; // +1 for the null terminator equivalent
            Some(contents)
        }
        Err(_) => {
            eprintln!("Read error from file {:?}", path);
            None
        }
    }
}

/// Returns the string contents of the file at `path`, or `None` on error.
pub fn file2str(path: &str) -> Option<String> {
    let path = Path::new(path);
    let mut file = match File::open(&path) {
        Ok(file) => file,
        Err(_) => {
            eprintln!("Unable to open file {:?}", path);
            return None;
        }
    };

    let mut contents = String::new();
    match file.read_to_string(&mut contents) {
        Ok(_) => Some(contents),
        Err(_) => {
            eprintln!("Read error from file {:?}", path);
            None
        }
    }
}
