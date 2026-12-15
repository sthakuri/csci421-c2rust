use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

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
    let mut line = String::new();

    while let Some(read_line) = readline(&file) {
        let len = read_line.len();
        if len == 0 {
            continue;
        }

        let mut count = 0;
        let mut current_code = 0;
        let mut had_token = false;

        while count < len {
            let c = read_line.chars().nth(count).unwrap();
            if c == '#' || count >= len {
                break;
            }

            if read_line[count..].starts_with("slothy") {
                byte_code[code_num] = 0x1;
                code_num += 1;
                count += 6;
                had_token = true;
            } else if read_line[count..].starts_with("sloth") {
                current_code += 1;
                count += 5;
                had_token = true;
            } else if read_line[count..].starts_with("and") {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                count += 3;
                had_token = true;
            } else if read_line[count..].starts_with("nap") {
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

    Some(SlothProgram {
        codes: byte_code,
        pc: 0,
    })
}

pub fn free_program(program: Option<SlothProgram>) {
    if let Some(mut p) = program {
        p.codes.clear();
    }
}

pub fn readline(file: &File) -> Option<String> {
    let mut line = String::new();
    match file.read_line(&mut line) {
        Ok(n) => {
            if n == 0 {
                return None;
            }
            line.pop(); // Remove newline character
            Some(line)
        }
        Err(_) => None,
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut count = 0;
    let mut buffer = [0; 1];

    loop {
        match file.read(&mut buffer) {
            Ok(n) => {
                if n == 0 {
                    break;
                }
                if buffer[0] == b'\n' {
                    count += 1;
                }
            }
            Err(_) => break,
        }
    }

    file.seek(SeekFrom::Start(0)).expect("Failed to seek to start of file");
    count * 3
}
