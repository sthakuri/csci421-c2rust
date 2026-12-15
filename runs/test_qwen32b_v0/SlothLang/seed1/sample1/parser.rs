use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{self, Read, BufRead};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = File::open(filename).map_err(|_| {
        eprintln!("[ERROR] File could not be opened.");
        throw::math_err("Failed to open file");
    }).ok()?;
    
    let num_codes = prog_len(&file);
    let mut byte_code = vec![0; num_codes];

    let mut code_num = 0;
    let mut had_token = false;

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap_or_default();
        let mut count = 0;
        let mut current_code = 0;

        while count < line.len() {
            match &line[count..] {
                s if s.starts_with("slothy") => {
                    byte_code[code_num] = 0x1;
                    code_num += 1;
                    count += 6;
                    had_token = true;
                },
                s if s.starts_with("sloth") => {
                    current_code += 1;
                    count += 5;
                    had_token = true;
                },
                s if s.starts_with("and") => {
                    byte_code[code_num] = current_code;
                    code_num += 1;
                    current_code = 0;
                    count += 3;
                    had_token = true;
                },
                s if s.starts_with("nap") => {
                    byte_code[code_num] = 0x0;
                    code_num += 1;
                    count += 3;
                    had_token = true;
                },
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
    }

    Some(SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory management is handled automatically by the ownership system.
    // There is no need to explicitly free the program as it will be dropped when it goes out of scope.
}

pub fn readline(_file: &std::fs::File) -> Option<String> {
    // This function is not used in the provided C code, so it's left unimplemented.
    // If needed, it can be implemented using BufReader and reading lines.
    unimplemented!()
}

pub fn prog_len(file: &std::fs::File) -> usize {
    let reader = io::BufReader::new(file);
    reader.lines().count() * 3
}
