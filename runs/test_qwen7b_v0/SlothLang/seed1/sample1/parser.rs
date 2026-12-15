use std::fs::File;
use std::io::{self, Read};
use std::collections::VecDeque;
use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;

fn read_line(file: &mut File) -> io::Result<Option<String>> {
    let mut buffer = String::new();
    match file.read_to_string(&mut buffer)? {
        0 => Ok(None),
        _ => {
            let mut iter = buffer.split('\n');
            let line = iter.next().unwrap_or("").trim().to_string();
            if !iter.as_str().is_empty() {
                file.rewind()?;
            }
            Ok(Some(line))
        },
    }
}

fn parse_file_path(filepath: &str) -> io::Result<File> {
    File::open(filepath).map_err(|e| {
        eprintln!("[ERROR] File could not be opened: {}", e);
        io::Error::new(io::ErrorKind::Other, "File could not be opened")
    })
}

fn parse_line(line: &str) -> Vec<u8> {
    line.chars()
        .filter_map(|c| match c.to_ascii_lowercase() {
            's' if c.is_ascii_uppercase() => Some(0x1),
            's' => Some(0x2),
            'a' => Some(0x0),
            'n' => Some(0x3),
            'p' => Some(0x0),
            _ => None,
        })
        .collect()
}

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let mut file = match parse_file_path(filename) {
        Ok(file) => file,
        Err(_) => return None,
    };

    let mut codes = Vec::new();
    loop {
        if let Some(line) = read_line(&mut file).ok()?.filter(|_| !codes.last().cloned().unwrap_or(0) == 0) {
            codes.extend(parse_line(&line));
        } else {
            break;
        }
    }

    Some(SlothProgram { codes, pc: 0 })
}

pub fn free_program(program: Option<SlothProgram>) {
    drop(program)
}

pub fn readline(file: &File) -> Option<String> {
    let mut buffer = String::with_capacity(100);
    file.read_to_string(&mut buffer).ok()?;
    let line = buffer.trim().to_string();
    Some(line)
}

pub fn prog_len(file: &File) -> usize {
    let mut content = String::new();
    file.read_to_string(&mut content).ok()?;
    content.matches('\n').count() * 3
}
