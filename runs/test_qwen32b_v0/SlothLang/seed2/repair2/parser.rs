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
    let mut byte_code = vec![0; num_codes];

    let reader = BufReader::new(file);
    let mut code_num = 0;
    let mut current_code = 0;
    let mut had_token = false;

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue,
        };
        let len = line.len();
        let mut count = 0;

        while count < len {
            let c = line.chars().nth(count).unwrap();
            if c == '#' {
                break;
            }

            if line[count..].starts_with("slothy") {
                byte_code[code_num] = 0x1;
                code_num += 1;
                count += 6;
                had_token = true;
            } else if line[count..].starts_with("sloth") {
                current_code += 1;
                count += 5;
                had_token = true;
            } else if line[count..].starts_with("and") {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                count += 3;
                had_token = true;
            } else if line[count..].starts_with("nap") {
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

pub fn free_program(program: Option<SlothProgram>) {
    drop(program);
}

pub fn readline(_file: &std::fs::File) -> Option<String> {
    // This function is not used in the provided C code, so it's left unimplemented.
    // If needed, it can be implemented similarly to the C version using BufReader.
    unimplemented!()
}

pub fn prog_len(file: &std::fs::File) -> usize {
    let reader = BufReader::new(file);
    let mut count = 0;
    for _line in reader.lines() {
        count += 1;
    }
    count * 3
}
