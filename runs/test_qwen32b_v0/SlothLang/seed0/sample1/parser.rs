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

        for c in read_line.chars().take_while(|&c| c != '#' && !c.is_whitespace()) {
            match &read_line[line.len()..line.len() + 6] {
                "slothy" => {
                    byte_code[code_num] = 0x1;
                    code_num += 1;
                    current_code = 0;
                    had_token = true;
                    line.drain(..6);
                },
                _ => (),
            };
            match &read_line[line.len()..line.len() + 5] {
                "sloth" => {
                    current_code += 1;
                    had_token = true;
                    line.drain(..5);
                },
                _ => (),
            };
            match &read_line[line.len()..line.len() + 3] {
                "and" => {
                    byte_code[code_num] = current_code;
                    code_num += 1;
                    current_code = 0;
                    had_token = true;
                    line.drain(..3);
                },
                "nap" => {
                    byte_code[code_num] = 0x0;
                    code_num += 1;
                    current_code = 0;
                    had_token = true;
                    line.drain(..3);
                },
                _ => (),
            };
            if !had_token {
                line.remove(0);
            } else {
                had_token = false;
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
            current_code = 0;
        }
    }

    Some(SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory is automatically managed, so there's no need to manually free the program.
}

pub fn readline(file: &File) -> Option<String> {
    let mut line = String::new();
    match file.read_line(&mut line) {
        Ok(n) if n == 0 => None, // End of file
        Ok(_) => Some(line.trim_end().to_string()),
        Err(_) => None,
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut len = 0;
    let mut reader = io::BufReader::new(file);
    let mut buffer = String::new();
    while let Ok(n) = reader.read_line(&mut buffer) {
        if n == 0 {
            break;
        }
        len += 3;
        buffer.clear();
    }
    // Reset the file cursor to the beginning
    file.seek(io::SeekFrom::Start(0)).expect("Failed to seek to start of file");
    len
}
