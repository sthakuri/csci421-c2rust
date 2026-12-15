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

        let chars: Vec<char> = line.chars().collect();
        for (count, &c) in chars.iter().enumerate() {
            if c == '#' {
                break;
            }

            if count + 6 <= chars.len() && &chars[count..count + 6] == &['s', 'l', 'o', 't', 'h', 'y'] {
                byte_code[code_num] = 0x1;
                code_num += 1;
                current_code = 0;
                had_token = true;
                line.drain(count..count + 6);
            } else if count + 5 <= chars.len() && &chars[count..count + 5] == &['s', 'l', 'o', 't', 'h'] {
                current_code += 1;
                had_token = true;
                line.drain(count..count + 5);
            } else if count + 3 <= chars.len() && &chars[count..count + 3] == &['a', 'n', 'd'] {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                had_token = true;
                line.drain(count..count + 3);
            } else if count + 3 <= chars.len() && &chars[count..count + 3] == &['n', 'a', 'p'] {
                byte_code[code_num] = 0x0;
                code_num += 1;
                current_code = 0;
                had_token = true;
                line.drain(count..count + 3);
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

pub fn free_program(program: Option<SlothProgram>) {
    drop(program);
}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(_) => {
            if line.ends_with('\n') {
                line.pop(); // Remove newline character
            }
            Some(line)
        },
        Err(_) => None,
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut count = 0;
    let mut buffer = [0; 1];
    while let Ok(n) = reader.read(&mut buffer) {
        if n == 0 {
            break;
        }
        if buffer[0] == b'\n' {
            count += 1;
        }
    }
    file.rewind().expect("Unable to rewind file");
    count * 3
}
