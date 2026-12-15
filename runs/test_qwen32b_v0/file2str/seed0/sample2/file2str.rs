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

    let file_len = metadata.len() as u32;
    let mut contents = String::with_capacity(file_len as usize);

    if let Err(_) = file.read_to_string(&mut contents) {
        eprintln!("Read error on file {:?}", path);
        return None;
    }

    *len = file_len + 1; // Include null terminator in length
    Some(contents)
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
    if let Err(_) = file.read_to_string(&mut contents) {
        eprintln!("Read error on file {:?}", path);
        return None;
    }

    Some(contents)
}
