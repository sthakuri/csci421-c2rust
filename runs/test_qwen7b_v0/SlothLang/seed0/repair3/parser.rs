use std::fs::File;
use std::io::{self, BufRead, BufReader};
use crate::{slothvm, stack, throw, throw::op_err};

pub fn parse(filename: &str) -> Option<slothvm::SlothProgram> {
    let file = File::open(filename).ok()?;
    let mut reader = BufReader::new(file);
    let mut lines = reader.lines().flatten();
    let num_codes = prog_len(&mut reader);
    let mut byte_code = vec![0u8; num_codes];

    loop {
        match lines.next() {
            Some(line) => {
                let line = line.trim_start_matches('#').trim();
                if line.is_empty() { continue; }
                let mut current_code = 0;
                let mut had_token = false;
                for token in line.split_whitespace() {
                    match token {
                        "slothy" => {
                            byte_code.push(0x1);
                            had_token = true;
                        },
                        "sloth" => {
                            current_code |= 0x1;
                        },
                        "and" => {
                            byte_code.push(current_code);
                            had_token = true;
                        },
                        "nap" => {
                            byte_code.push(0x0);
                            had_token = true;
                        },
                        _ => (),
                    }
                }
                if had_token {
                    byte_code.push(current_code);
                }
            },
            None => break,
        }
    }

    Some(slothvm::SlothProgram {
        codes: Rc::new(byte_code),
        pc: 0,
    })
}

pub fn free_program(_program: Option<slothvm::SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    line.pop(); // Remove the newline character
    Some(line)
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut line_count = 0;
    for _ in reader.by_ref().lines().flatten() {
        line_count += 1;
    }
    reader.rewind().unwrap();
    line_count * 3
}
