use std::fs::File;
use std::io::{self, Read};
use std::ffi::CString;

/// Returns the string contents of the file at `path` and sets the file length in `len`.
/// Returns `None` on error.
pub fn file2strl(path: &str, len: &mut u32) -> Option<String> {
    let c_path = CString::new(path).expect("CString conversion failed");

    match File::open(&c_path) {
        Err(_) => {
            eprintln!("Unable to open file {}", path);
            None
        }
        Ok(mut file) => {
            let mut metadata = file.metadata().unwrap();
            let file_len = metadata.len();

            let mut contents = vec![0u8; file_len as usize];
            match file.read_exact(&mut contents) {
                Err(_) => {
                    eprintln!("Read error");
                    None
                }
                Ok(_) => {
                    if let Some(ref mut len_out) = *len {
                        *len_out = file_len + 1;
                    }
                    Some(String::from_utf8_lossy(&contents).into_owned())
                }
            }
        }
    }
}

/// Returns the string contents of the file at `path`, or `None` on error.
pub fn file2str(path: &str) -> Option<String> {
    file2strl(path, &mut 0)
}
