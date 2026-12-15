use std::fs::File;
use std::io::{BufRead, BufReader};
use crate::throw;
use crate::slothvm::{SlothProgram, UByte};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = File::open(filename).map_err(|_| throw::math_err("Could not open file"))?;
    let reader = BufReader::new(file);
    let mut codes = Vec::new();
    for line in reader.lines() {
        let line = line.map_err(|_| throw::math_err("Error reading file"))?;
        if line.trim().starts_with('#') || line.is_empty() {
            continue;
        }
        let mut current_code = 0;
        let mut had_token = false;
        let line = line.replace(' ', "");
        for token in line.split(':').filter_map(|token| token.parse::<u8>().ok()) {
            if had_token {
                codes.push(current_code);
                had_token = false;
            }
            match token {
                0x1 => current_code |= 0x1,
                0x2 => current_code <<= 1,
                0x4 => codes.push(current_code),
                _ => throw::op_err("operation", token),
            }
            had_token = true;
        }
        if had_token {
            codes.push(current_code);
        }
    }
    Some(SlothProgram { codes, pc: 0 })
}

pub fn free_program(program: Option<SlothProgram>) {
    drop(program);
}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    Some(line)
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = BufReader::new(file);
    let mut count = 0;
    loop {
        let mut buffer = [0; 1024];
        let bytes_read = reader.read(&mut buffer).unwrap_or(0);
        if bytes_read == 0 {
            break;
        }
        count += bytes_read.count_ones() as usize;
    }
    count * 3
}
