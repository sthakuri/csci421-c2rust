use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug)]
pub struct SlothProgram {
    pub codes: Vec<u8>,
}

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = File::open(filename).unwrap_or_else(|_| {
        eprintln!("[ERROR] File could not be opened.");
        exit(1);
    });

    let reader = BufReader::new(file);
    let mut codes = Vec::new();
    for line_result in reader.lines() {
        if let Ok(line) = line_result {
            codes.extend(parse_line(&line));
        }
    }

    Some(SlothProgram { codes })
}

fn parse_line(line: &str) -> Vec<u8> {
    let mut codes = Vec::new();
    let mut current_code = 0u8;
    let mut had_token = false;

    for token in line.split_whitespace().filter(|&token| !token.starts_with('#')) {
        match token.to_lowercase().as_str() {
            "slothy" => {
                codes.push(1);
                had_token = true;
            }
            "sloth" => {
                current_code += 1;
                had_token = true;
            }
            "and" => {
                codes.push(current_code);
                current_code = 0;
                had_token = true;
            }
            "nap" => {
                codes.push(0);
                had_token = true;
            }
            _ => {}
        }
    }

    if had_token {
        codes.push(current_code);
    }

    codes
}

pub fn free_program(_program: Option<SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut buffer = String::new();
    match file.read_line(&mut buffer) {
        Ok(_) => {
            let line = buffer.trim_end_matches('\n').to_string();
            if line.is_empty() {
                Some("-1".into())
            } else {
                Some(line)
            }
        }
        Err(_) => None,
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut lines = BufReader::new(file).lines();
    let mut count = 0;
    while lines.next().is_some() {
        count += 1;
    }
    count * 3
}
