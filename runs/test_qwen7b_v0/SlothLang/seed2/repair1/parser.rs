use std::fs::File;
use std::io::{BufRead, BufReader};
use crate::slothvm::SlothProgram;

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = File::open(filename).ok()?;
    let reader = BufReader::new(file);
    let mut byte_code = Vec::new();
    let mut pc = 0;

    for line in reader.lines() {
        let line = line.unwrap_or_default();
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        for token in tokens.iter().rev() {
            match token.to_lowercase().as_str() {
                "slothy" => {
                    byte_code.insert(pc, 0x1);
                    pc += 1;
                },
                "sloth" => {
                    pc -= 1;
                    byte_code[pc] |= 1 << ((token.len() as u8 - 1) % 4);
                },
                "and" => {
                    pc -= 1;
                    byte_code[pc] <<= 1;
                    pc += 1;
                },
                "nap" => {
                    byte_code.insert(pc, 0x0);
                    pc += 1;
                },
                _ => {}
            }
        }
    }

    Some(SlothProgram { codes: byte_code, pc })
}

pub fn free_program(_program: Option<SlothProgram>) {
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
    file.metadata().unwrap().len() as usize
}
