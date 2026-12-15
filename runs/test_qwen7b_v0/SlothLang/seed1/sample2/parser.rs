use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;

pub fn parse(filename: &str) -> Option<slothvm::SlothProgram> {
    let mut file = File::open(filename).map_err(|_| io::Error::new(io::ErrorKind::Other, "File could not be opened"))?;
    let mut content = String::new();
    file.read_to_string(&mut content).map_err(|_| io::Error::new(io::ErrorKind::Other, "Failed to read file"))?;

    let num_codes = content.chars().filter(|&c| c == '\n').count() * 3;
    let mut byte_code = vec![0u8; num_codes];

    let lines: Vec<&str> = content.lines().collect();
    let mut code_num = 0;

    for line in lines {
        if line.trim().starts_with('#') || line.trim().is_empty() {
            continue;
        }

        let mut current_code = 0;
        let mut had_token = false;

        for word in line.split_whitespace() {
            match word.to_lowercase().as_str() {
                "slothy" => {
                    byte_code[code_num] = slothvm::Opcodes::Exit as u8;
                    code_num += 1;
                    had_token = true;
                },
                "sloth" => {
                    current_code |= 0x01;
                },
                "and" => {
                    byte_code[code_num] = current_code;
                    code_num += 1;
                    current_code = 0;
                    had_token = true;
                },
                "nap" => {
                    byte_code[code_num] = slothvm::Opcodes::Exit as u8;
                    code_num += 1;
                    had_token = true;
                },
                _ => {}
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
        }
    }

    Some(slothvm::SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(_program: Option<slothvm::SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut buffer = String::new();
    if reader.read_line(&mut buffer).is_ok() {
        Some(buffer.trim_end_matches('\n').to_string())
    } else {
        None
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut buffer = String::new();
    let mut count = 0;
    while reader.read_line(&mut buffer).is_ok() {
        if !buffer.trim().starts_with('#') && !buffer.trim().is_empty() {
            count += 1;
        }
        buffer.clear();
    }
    count * 3
}
