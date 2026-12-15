use std::fs::File;
use std::io::{BufRead, BufReader};
use crate::{throw, slothvm};

pub fn parse(filename: &str) -> Option<slothvm::SlothProgram> {
    let file = File::open(filename).map_err(|_| throw::math_err("Could not open file")).ok()?;
    let reader = BufReader::new(file);
    let mut codes: Vec<u8> = Vec::new();

    for line in reader.lines() {
        let line = line.map_err(|_| throw::math_err("Error reading line"))?;
        let line = line.trim().split('#').next().unwrap_or("").trim();
        if line.is_empty() { continue; }

        let mut tokens = line.split_whitespace();
        while let Some(token) = tokens.next() {
            match token.to_lowercase().as_str() {
                "slothy" => codes.push(0x1),
                "sloth" => codes.push(codes.last().cloned().unwrap_or_default() + 1),
                "and" => {
                    if codes.len() < 2 { throw::op_err("operation", 0x0A); }
                    codes.pop();
                },
                "nap" => codes.push(0x0),
                _ => continue,
            }
        }
    }

    Some(slothvm::SlothProgram { codes, pc: 0 })
}

pub fn free_program(_program: Option<slothvm::SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let bytes_read = reader.read_line(&mut line).map_err(|_| throw::math_err("Error reading line")).ok()?;
    if bytes_read == 0 || line.starts_with('#') { return None; }
    Some(line.trim_end().to_string())
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = BufReader::new(file);
    let mut count = 0;
    loop {
        let mut buf = [0u8; 1];
        if reader.read_exact(&mut buf).is_err() { break; }
        if buf[0] == b'\n' { count += 1; }
    }
    count * 3
}
