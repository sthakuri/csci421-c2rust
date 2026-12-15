use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{self, BufRead};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = match File::open(filename) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("[ERROR] File could not be opened.");
            return None;
        }
    };

    let num_codes = prog_len(&file);
    let mut byte_code = vec![0; num_codes];

    let mut code_num = 0;
    let mut current_code = 0;
    let mut had_token = false;

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();
        let mut count = 0;

        if line.is_empty() {
            continue;
        }

        let chars: Vec<char> = line.chars().collect();
        while count < chars.len() {
            let c = chars[count];

            if c == '#' {
                break;
            }

            if count + 6 <= chars.len() && &chars[count..count + 6] == &['s', 'l', 'o', 't', 'h', 'y'] {
                byte_code[code_num] = 0x1;
                code_num += 1;
                count += 6;
                had_token = true;
            } else if count + 5 <= chars.len() && &chars[count..count + 5] == &['s', 'l', 'o', 't', 'h'] {
                current_code += 1;
                count += 5;
                had_token = true;
            } else if count + 3 <= chars.len() && &chars[count..count + 3] == &['a', 'n', 'd'] {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                count += 3;
                had_token = true;
            } else if count + 3 <= chars.len() && &chars[count..count + 3] == &['n', 'a', 'p'] {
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
    }

    Some(SlothProgram {
        codes: byte_code,
        pc: 0,
    })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory management is handled by the ownership system, so no explicit free is necessary.
}

pub fn readline(_file: &File) -> Option<String> {
    // Not implemented as it's not used in the final program flow.
    None
}

pub fn prog_len(file: &File) -> usize {
    let reader = io::BufReader::new(file);
    reader.lines().count() * 3
}
