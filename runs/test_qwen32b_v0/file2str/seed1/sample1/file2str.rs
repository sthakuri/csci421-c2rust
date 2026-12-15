use std::fs::File;
use std::io::{self, Read};

/// Returns the string contents of the file at `path` and sets the file length in `len`.
/// Returns `None` on error.
pub fn file2strl(path: &str, len: &mut u32) -> Option<String> {
    match read_file_contents(path) {
        Ok(contents) => {
            *len = contents.len() as u32;
            Some(contents)
        },
        Err(_) => None,
    }
}

/// Returns the string contents of the file at `path`, or `None` on error.
pub fn file2str(path: &str) -> Option<String> {
    read_file_contents(path).ok()
}

fn read_file_contents(path: &str) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}
