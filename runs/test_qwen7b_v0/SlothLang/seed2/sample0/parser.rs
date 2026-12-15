use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use crate::slothvm::SlothProgram;

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let mut s_file = File::open(filename).ok()?;
    let mut byte_code = Vec::new();
    let mut pc = 0;

    loop {
        let mut line = String::new();
        if s_file.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }

        let mut count = 0;
        let mut current_code = 0;
        let mut had_token = false;

        for token in line.split_whitespace().filter(|&s| !s.starts_with('#')) {
            match token.to_lowercase().as_str() {
                "slothy" => {
                    byte_code.push(0x1);
                    current_code = 0;
                    had_token = true;
                },
                "sloth" => {
                    current_code += 1;
                    had_token = true;
                },
                "and" => {
                    byte_code.push(current_code);
                    current_code = 0;
                    had_token = true;
                },
                "nap" => {
                    byte_code.push(0x0);
                    current_code = 0;
                    had_token = true;
                },
                _ => {}
            }
        }

        if had_token {
            byte_code.push(current_code);
        }
    }

    Some(SlothProgram { codes: byte_code, pc })
}

pub fn free_program(mut _program: Option<SlothProgram>) {
    // No need to free in Rust as memory is managed automatically
}

pub fn readline(file: &File) -> Option<String> {
    let reader = BufReader::new(file);
    for line in reader.lines() {
        if let Ok(line) = line {
            if !line.trim().is_empty() && !line.starts_with('#') {
                return Some(line.trim().to_string());
            }
        }
    }
    None
}

pub fn prog_len(file: &File) -> usize {
    let mut len = 0;
    let mut buffer = [0u8; 1];

    while file.read_exact(&mut buffer).is_ok() {
        if buffer[0] == b'\n' {
            len += 3;
        } else {
            len += 1;
        }
    }

    file.seek(std::io::SeekFrom::Start(0)).unwrap();
    len
}
