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

    let mut code_num = 0;
    let mut had_token = false;

    let mut line = String::new();
    while let Ok(n) = file.read_line(&mut line) {
        if n == 0 {
            break;
        }

        if line.starts_with('#') || line.trim().is_empty() {
            line.clear();
            continue;
        }

        let mut count = 0;
        let mut current_code = 0u8;

        while count < line.len() {
            let c = line.as_bytes()[count];
            if c == b'#' || c == b'\n' {
                break;
            }

            if &line[count..count+6] == "slothy" {
                byte_code[code_num] = 0x1;
                code_num += 1;
                count += 6;
                had_token = true;
            } else if &line[count..count+5] == "sloth" {
                current_code += 1;
                count += 5;
                had_token = true;
            } else if &line[count..count+3] == "and" {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                count += 3;
                had_token = true;
            } else if &line[count..count+3] == "nap" {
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
            had_token = false;
        }

        line.clear();
    }

    Some(SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(program: Option<SlothProgram>) {
    drop(program);
}

pub fn readline(file: &std::fs::File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return None;
    }
    line.pop(); // Remove newline character
    Some(line)
}

pub fn prog_len(file: &std::fs::File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut count = 0;
    let mut buffer = [0; 1024];
    loop {
        let bytes_read = reader.read(&mut buffer).unwrap_or(0);
        if bytes_read == 0 {
            break;
        }
        count += bytes_read;
    }
    file.rewind().expect("Failed to rewind file");
    count * 3
}
