use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn parse(filename: &str) -> Option<slothvm::SlothProgram> {
    let file = File::open(filename).ok()?;
    let reader = BufReader::new(file);
    let mut codes = Vec::new();
    for line in reader.lines() {
        let line = line.ok()?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        for token in line.split_whitespace() {
            match token {
                "slothy" => codes.push(0x1),
                "sloth" => codes.push(0x2),
                "and" => {
                    let code = codes.pop().unwrap_or(0);
                    codes.push(code);
                }
                "nap" => codes.push(0x0),
                _ => {}
            }
        }
    }
    Some(slothvm::SlothProgram { codes, pc: 0 })
}

pub fn free_program(_program: Option<slothvm::SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut buf_reader = BufReader::new(file);
    let mut line = String::new();
    if buf_reader.read_line(&mut line).is_err() {
        return None;
    }
    Some(line)
}

pub fn prog_len(file: &File) -> usize {
    let reader = BufReader::new(file);
    let mut count = 0;
    for _ in reader.lines() {
        count += 1;
    }
    count * 3
}
