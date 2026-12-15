use std::fs::File;
use std::io::{self, Read, BufReader};

#[derive(Debug)]
pub struct SlothProgram {
    pub codes: Vec<u8>,
    pub pc: usize,
}

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let mut file = File::open(filename).ok()?;
    let mut contents = String::new();
    file.read_to_string(&mut contents).ok()?;

    let mut codes = Vec::new();
    let mut current_code = 0;

    for line in contents.lines().filter(|line| !line.trim_start().starts_with('#')) {
        for token in line.split_whitespace() {
            match token.to_lowercase().as_str() {
                "slothy" => {
                    codes.push(0x1);
                    current_code = 0;
                },
                "sloth" => current_code |= 0x1,
                "and" => {
                    codes.push(current_code);
                    current_code = 0;
                },
                "nap" => codes.push(0x0),
                _ => (),
            }
        }
        if current_code != 0 {
            codes.push(current_code);
            current_code = 0;
        }
    }

    Some(SlothProgram { codes, pc: 0 })
}

pub fn free_program(_program: Option<SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    Some(line.trim_end().to_string())
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = BufReader::new(file);
    let mut contents = String::new();
    reader.read_to_string(&mut contents).ok()?;

    let mut count = 0;
    for c in contents.chars() {
        if c == '\n' {
            count += 1;
        }
    }
    count * 3
}
