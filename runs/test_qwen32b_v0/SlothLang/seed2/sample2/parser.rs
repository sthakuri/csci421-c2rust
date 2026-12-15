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
    let mut byte_code = vec![0u8; num_codes];

    let mut line = String::new();
    let mut code_num = 0;
    let mut current_code = 0u8;
    let mut had_token = false;

    while let Some(read_line) = readline(&file) {
        if read_line.is_empty() {
            continue;
        }

        let mut chars = read_line.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '#' || c == '\0' {
                break;
            }

            if chars.as_str().starts_with("slothy") {
                byte_code[code_num] = 0x1;
                code_num += 1;
                chars.nth(5); // skip "slothy"
                had_token = true;
            } else if chars.as_str().starts_with("sloth") {
                current_code += 1;
                chars.nth(4); // skip "sloth"
                had_token = true;
            } else if chars.as_str().starts_with("and") {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                chars.nth(2); // skip "and"
                had_token = true;
            } else if chars.as_str().starts_with("nap") {
                byte_code[code_num] = 0x0;
                code_num += 1;
                chars.nth(2); // skip "nap"
                had_token = true;
            } else {
                // Ignore any other characters
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
            had_token = false;
        }
    }

    Some(SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory management is handled automatically, so we don't need to explicitly free memory.
}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return None; // End of file
    }
    line.pop(); // Remove newline character
    Some(line)
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut count = 0;
    loop {
        let mut buffer = [0; 1];
        if reader.read_exact(&mut buffer).is_err() {
            break;
        }
        if buffer[0] == b'\n' {
            count += 3; // Each line contributes 3 bytes in the bytecode
        }
    }
    file.seek(io::SeekFrom::Start(0)).unwrap(); // Reset file pointer to the beginning
    count
}
