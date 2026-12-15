use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{BufRead, BufReader};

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

    let reader = BufReader::new(file);
    let mut code_num = 0;
    let mut current_code = 0u8;
    let mut had_token = false;

    for line in reader.lines() {
        let line = line.unwrap_or_else(|_| String::new());
        let len = line.len();
        if len == 0 {
            continue;
        }

        let mut count = 0;
        current_code = 0;
        had_token = false;

        while count < len && line.as_bytes()[count] != b'#' {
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
    }

    Some(SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory is automatically managed, so there's no need to manually free the program.
}

pub fn readline(_file: &std::fs::File) -> Option<String> {
    // This function was originally used for reading lines in C, but in Rust, we handle this in the parse function using BufReader.
    unimplemented!()
}

pub fn prog_len(file: &std::fs::File) -> usize {
    let reader = BufReader::new(file);
    reader.lines().count() * 3
}
