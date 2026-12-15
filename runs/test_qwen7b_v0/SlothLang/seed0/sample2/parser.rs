use crate::{throw, slothvm};
use std::fs::File;
use std::io::{self, Read};

pub fn parse(filename: &str) -> Option<slothvm::SlothProgram> {
    let mut file = File::open(filename).ok()?;
    let mut contents = String::new();
    file.read_to_string(&mut contents).ok()?;

    let mut program = slothvm::SlothProgram { codes: vec![], pc: 0 };
    let lines: Vec<&str> = contents.lines().filter_map(|line| !line.trim_start().starts_with('#')).collect();

    for line in lines {
        let mut tokens = line.split_whitespace();
        while let Some(token) = tokens.next() {
            match token.to_lowercase().as_str() {
                "slothy" => program.codes.push(0x1),
                "sloth" => program.codes.push(0x2),
                "and" => program.codes.push(program.codes.last().cloned().unwrap_or(0)),
                "nap" => program.codes.push(0x0),
                _ => continue,
            }
        }
    }

    Some(program)
}

pub fn free_program(_program: Option<slothvm::SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut buffer = String::new();
    file.read_to_string(&mut buffer).ok()?;
    Some(buffer.trim_end_matches('\n').to_string())
}

pub fn prog_len(file: &File) -> usize {
    let mut buffer = String::new();
    file.read_to_string(&mut buffer).ok()?;
    buffer.matches('\n').count() * 3
}
