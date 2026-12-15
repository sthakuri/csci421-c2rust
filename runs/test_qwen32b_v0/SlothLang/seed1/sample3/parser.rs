use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let path = Path::new(filename);
    let display = path.display();

    let file = match File::open(&path) {
        Err(_) => {
            eprintln!("[ERROR] File could not be opened: {}", display);
            return None;
        },
        Ok(file) => file,
    };

    let num_codes = prog_len(&file);
    let mut byte_code = vec![0u8; num_codes];

    let reader = BufReader::new(file);
    let mut code_num = 0;
    for line in reader.lines() {
        let line = match line {
            Err(_) => break,
            Ok(line) => line,
        };

        let mut current_code = 0;
        let mut had_token = false;

        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '#' || c.is_whitespace() {
                continue;
            }

            match &line[chars.byte_index()..] {
                s if s.starts_with("slothy") => {
                    byte_code[code_num] = 0x1;
                    code_num += 1;
                    had_token = true;
                    chars.nth(5); // Skip the next 5 characters
                },
                s if s.starts_with("sloth") => {
                    current_code += 1;
                    had_token = true;
                    chars.nth(4); // Skip the next 4 characters
                },
                s if s.starts_with("and") => {
                    byte_code[code_num] = current_code;
                    code_num += 1;
                    current_code = 0;
                    had_token = true;
                    chars.nth(2); // Skip the next 2 characters
                },
                s if s.starts_with("nap") => {
                    byte_code[code_num] = 0x0;
                    code_num += 1;
                    had_token = true;
                    chars.nth(2); // Skip the next 2 characters
                },
                _ => (),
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
    // In Rust, memory is managed automatically, so there's no need to explicitly free the program.
}

pub fn readline(_file: &std::fs::File) -> Option<String> {
    // This function is not used in the final parse implementation, but if needed, it can be implemented similarly to the C version.
    unimplemented!()
}

pub fn prog_len(file: &std::fs::File) -> usize {
    let reader = BufReader::new(file);
    reader.lines().count() * 3
}
