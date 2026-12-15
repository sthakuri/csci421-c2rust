use std::fs::File;
use std::io::{BufRead, BufReader};
use crate::slothvm::SlothProgram;

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = File::open(filename).ok()?;
    let mut reader = BufReader::new(file);
    let mut codes = Vec::new();

    loop {
        let line = reader.lines().next()?.unwrap();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        for token in tokens {
            match token.to_lowercase().as_str() {
                "slothy" => codes.push(0x1),
                "sloth" => {
                    codes.push(codes.last().cloned().unwrap_or(0) + 1)
                },
                "and" => {
                    codes.push(codes.pop().unwrap());
                },
                "nap" => codes.push(0x0),
                _ => {}
            }
        }
        if codes.iter().all(|&x| x == 0) {
            break;
        }
    }

    Some(SlothProgram { codes })
}

pub fn free_program(_program: Option<SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    Some(line.trim_end_matches('\n').to_string())
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = BufReader::new(file);
    let mut count = 0;

    while let Ok(Some(byte)) = reader.bytes().next() {
        if byte == b'\n' {
            count += 1;
        }
    }

    count * 3
}
