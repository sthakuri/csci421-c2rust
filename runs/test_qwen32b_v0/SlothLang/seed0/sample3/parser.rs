use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{self, Read};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let mut file = match File::open(filename) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("[ERROR] File could not be opened.");
            return None;
        }
    };

    let num_codes = prog_len(&file);
    let mut byte_code = vec![0; num_codes];

    let mut line = String::new();
    let mut code_num = 0;
    let mut current_code = 0;
    let mut had_token = false;

    while let Ok(bytes_read) = file.read_line(&mut line) {
        if bytes_read == 0 {
            break;
        }

        if line.starts_with('#') || line.trim().is_empty() {
            line.clear();
            continue;
        }

        let trimmed_line = line.trim();
        let mut count = 0;

        while count < trimmed_line.len() {
            let token = &trimmed_line[count..];

            match token {
                t if t.starts_with("slothy") => {
                    byte_code[code_num] = 0x1;
                    code_num += 1;
                    count += 6;
                    had_token = true;
                }
                t if t.starts_with("sloth") => {
                    current_code += 1;
                    count += 5;
                    had_token = true;
                }
                t if t.starts_with("and") => {
                    byte_code[code_num] = current_code;
                    code_num += 1;
                    current_code = 0;
                    count += 3;
                    had_token = true;
                }
                t if t.starts_with("nap") => {
                    byte_code[code_num] = 0x0;
                    code_num += 1;
                    count += 3;
                    had_token = true;
                }
                _ => {
                    count += 1;
                }
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
            had_token = false;
        }

        line.clear();
    }

    Some(SlothProgram {
        codes: byte_code,
        pc: 0,
    })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory is managed automatically, so there's no need to explicitly free memory.
}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut line = String::new();
    if reader.read_line(&mut line).is_ok() {
        if line.is_empty() || line.ends_with('\n') {
            line.pop(); // Remove newline character
        }
        Some(line)
    } else {
        None
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut count = 0;
    let mut line = String::new();

    while reader.read_line(&mut line).unwrap_or(0) > 0 {
        count += 1;
        line.clear();
    }

    file.seek(io::SeekFrom::Start(0)).expect("Failed to seek to start of file");
    count * 3
}
