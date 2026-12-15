use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{self, BufReader, Read, BufRead, Seek};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = match File::open(filename) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("[ERROR] File could not be opened.");
            return None;
        }
    };

    let num_codes = prog_len(&file);
    let mut byte_code = vec![0u8; num_codes];

    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut code_num = 0;

    while reader.read_line(&mut line).unwrap_or(0) > 0 {
        if line.is_empty() {
            line.clear();
            continue;
        }

        let mut count = 0;
        let mut current_code = 0u8;
        let mut had_token = false;

        while count < line.len() {
            let c = line.chars().nth(count).unwrap();

            if c == '#' || c.is_whitespace() {
                break;
            }

            if &line[count..count + 6] == "slothy" {
                byte_code[code_num] = 0x1;
                code_num += 1;
                count += 6;
                had_token = true;
            } else if &line[count..count + 5] == "sloth" {
                current_code += 1;
                count += 5;
                had_token = true;
            } else if &line[count..count + 3] == "and" {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                count += 3;
                had_token = true;
            } else if &line[count..count + 3] == "nap" {
                byte_code[code_num] = 0x0;
                code_num += 1;
                count += 3;
                had_token = true;
            } else {
                count += 1;
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
        }

        line.clear();
    }

    Some(SlothProgram {
        codes: byte_code,
        pc: 0,
    })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory is automatically managed, so no need to manually free memory.
}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(n) if n == 0 => None, // End of file
        Ok(_) => {
            line.pop(); // Remove newline character
            Some(line)
        },
        Err(_) => None,
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = BufReader::new(file);
    let mut count = 0;
    let mut line = String::new();

    while reader.read_line(&mut line).unwrap_or(0) > 0 {
        count += 3;
        line.clear();
    }

    // Reset the file cursor to the beginning
    reader.seek(io::SeekFrom::Start(0)).expect("Failed to seek to start of file");
    count
}
