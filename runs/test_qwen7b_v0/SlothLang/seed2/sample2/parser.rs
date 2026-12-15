use std::fs::File;
use std::io::{self, Read};
use crate::throw;
use crate::slothvm::SlothProgram;

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let mut file = File::open(filename).ok()?;
    let num_codes = prog_len(&file);
    let mut byte_code = vec![0u8; num_codes];

    file.seek(io::SeekFrom::Start(0)).ok()?;
    let mut buffer = String::new();
    file.read_to_string(&mut buffer).ok()?;

    let mut byte_code_index = 0;
    let mut line = buffer.lines().peekable();

    while let Some(line_str) = line.next() {
        let line = line_str.trim_start_matches('#');
        if line.is_empty() { continue }

        let mut current_code = 0;
        let mut had_token = false;

        for word in line.split_whitespace() {
            match word.to_lowercase().as_str() {
                "slothy" => {
                    byte_code[byte_code_index] = Opcodes::Exit as u8;
                    byte_code_index += 1;
                    had_token = true;
                },
                "sloth" => {
                    current_code |= 0b0000_0001;
                },
                "and" => {
                    byte_code[byte_code_index] = current_code;
                    byte_code_index += 1;
                    current_code = 0;
                    had_token = true;
                },
                "nap" => {
                    byte_code[byte_code_index] = Opcodes::Push as u8;
                    byte_code[byte_code_index + 1] = Opcodes::Push as u8;
                    byte_code_index += 2;
                    had_token = true;
                },
                _ => {}
            }
        }

        if had_token {
            byte_code[byte_code_index] = current_code;
            byte_code_index += 1;
        }
    }

    Some(SlothProgram {
        codes: byte_code,
        pc: 0,
    })
}

pub fn free_program(program: Option<SlothProgram>) {
    if let Some(mut program) = program {
        drop(program);
    }
}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut line = String::new();

    match reader.read_line(&mut line) {
        Ok(_) => Some(line.trim_end().to_string()),
        Err(_) => None,
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut count = 0;

    loop {
        let mut buffer = [0u8; 1];
        match reader.read_exact(&mut buffer) {
            Ok(_) if buffer[0] == b'\n' => count += 1,
            Ok(_) => (),
            Err(_) => break,
        }
    }

    count * 3
}
