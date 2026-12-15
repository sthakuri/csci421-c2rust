### FILE: src/vcd.rs
```rust
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::str;

pub fn isexpression(c: char) -> bool {
    match c {
        '-' | '0'..='9' | 'z' | 'Z' | 'x' | 'X' | 'b' | 'U' => true,
        _ => false,
    }
}

pub const VCD_SIGNAL_COUNT: usize = 32;
pub const VCD_VALUE_CHANGE_COUNT: usize = 4096;
pub const VCD_SIGNAL_SIZE: usize = 64;
pub const VCD_NAME_SIZE: usize = 32;
pub const VCD_TIME_UNIT_SIZE: usize = 8;
pub const VCD_VERSION_SIZE: usize = 64;
pub const VCD_DATE_SIZE: usize = 64;

pub type Timestamp = u32;

#[derive(Debug, Clone, Copy)]
pub struct ValueChange {
    pub timestamp: Timestamp,
    pub value: [u8; VCD_SIGNAL_SIZE],
}

#[derive(Debug)]
pub struct Signal {
    pub name: [u8; VCD_NAME_SIZE],
    pub size: usize,
    pub value_changes: Vec<ValueChange>,
}

#[derive(Debug)]
pub struct Timescale {
    pub unit: [u8; VCD_TIME_UNIT_SIZE],
    pub scale: usize,
}

#[derive(Debug)]
pub struct VCD {
    pub signals: Vec<Signal>,
    pub date: [u8; VCD_DATE_SIZE],
    pub version: [u8; VCD_VERSION_SIZE],
    pub timescale: Timescale,
}

impl VCD {
    pub fn read_from_path(path: &str) -> Result<Self, io::Error> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let mut vcd = VCD {
            signals: Vec::with_capacity(VCD_SIGNAL_COUNT),
            date: [0; VCD_DATE_SIZE],
            version: [0; VCD_VERSION_SIZE],
            timescale: Timescale {
                unit: [0; VCD_TIME_UNIT_SIZE],
                scale: 1,
            },
        };
        let mut current_timestamp = 0;
        let mut state = State::BeforeModuleDefinitions;

        let mut buffer = String::new();
        loop {
            buffer.clear();
            let bytes_read = reader.read_line(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }

            let line = buffer.trim_start();
            if line.starts_with('$') {
                let mut chars = line.chars().skip(1);
                let instruction = chars.by_ref().take_while(|&c| !c.is_whitespace()).collect::<String>();
                parse_instruction(line, &mut vcd, &mut state, &instruction)?;
                continue;
            }

            if line.starts_with('#') {
                current_timestamp = parse_timestamp(line)?;
                continue;
            }

            if isexpression(line.chars().next().unwrap_or(' ')) {
                parse_assignment(line, &mut vcd, current_timestamp)?;
                continue;
            }

            if line.chars().all(|c| c.is_whitespace()) {
                continue;
            }

            return Err(io::Error::new(io::ErrorKind::InvalidData, "Unexpected line format"));
        }

        Ok(vcd)
    }

    pub fn get_signal_by_name(&self, signal_name: &str) -> Option<&Signal> {
        self.signals.iter().find(|s| str::from_utf8(&s.name).unwrap_or("") == signal_name)
    }
}

impl Signal {
    pub fn get_value_at_timestamp(&self, timestamp: Timestamp) -> Option<&[u8; VCD_SIGNAL_SIZE]> {
        for value_change in &self.value_changes {
            if value_change.timestamp > timestamp {
                break;
            }
            return Some(&value_change.value);
        }
        None
    }
}

pub const BUFFER_LENGTH: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    BeforeModuleDefinitions,
    InsideTopModule,
    InsideInnerModules,
}

fn parse_instruction(
    line: &str,
    vcd: &mut VCD,
    state: &mut State,
    instruction: &str,
) -> Result<(), io::Error> {
    match instruction {
        "end" | "dumpvars" | "dumpall" => Ok(()),
        "scope" => {
            let scope_type = line.split_whitespace().nth(1).unwrap_or("");
            match *state {
                State::BeforeModuleDefinitions => *state = State::InsideTopModule,
                State::InsideTopModule => *state = State::InsideInnerModules,
                _ => {}
            }
            Ok(())
        }
        "upscope" | "enddefinitions" | "comment" => Ok(()),
        "var" => {
            if *state == State::InsideInnerModules {
                return Ok(());
            }

            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 4 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid var instruction"));
            }

            let size: usize = parts[2].parse().unwrap_or(0);
            let signal_id = parts[3];
            let name = parts[4];

            let index = get_signal_index(signal_id).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid signal ID"))?;
            if index >= vcd.signals.len() {
                vcd.signals.push(Signal {
                    name: [0; VCD_NAME_SIZE],
                    size: 0,
                    value_changes: Vec::with_capacity(VCD_VALUE_CHANGE_COUNT),
                });
            }

            let signal = &mut vcd.signals[index];
            if signal.size != 0 {
                return Ok(());
            }

            signal.size = size;
            signal.name[..name.len().min(VCD_NAME_SIZE)].copy_from_slice(name.as_bytes());

            Ok(())
        }
        "date" => {
            let date = line.splitn(2, '"').nth(1).unwrap_or("").trim_end_matches('"');
            vcd.date[..date.len().min(VCD_DATE_SIZE)].copy_from_slice(date.as_bytes());
            Ok(())
        }
        "version" => {
            let version = line.splitn(2, '"').nth(1).unwrap_or("").trim_end_matches('"');
            vcd.version[..version.len().min(VCD_VERSION_SIZE)].copy_from_slice(version.as_bytes());
            Ok(())
        }
        "timescale" => {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 3 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid timescale instruction"));
            }
            vcd.timescale.scale = parts[1].parse().unwrap_or(1);
            vcd.timescale.unit[..parts[2].len().min(VCD_TIME_UNIT_SIZE)].copy_from_slice(parts[2].as_bytes());
            Ok(())
        }
        _ => Err(io::Error::new(io::ErrorKind::InvalidData, "Unknown instruction")),
    }
}

fn parse_timestamp(line: &str) -> Result<Timestamp, io::Error> {
    line.splitn(2, '#')
        .nth(1)
        .and_then(|s| s.trim().parse().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid timestamp"))
}

fn parse_assignment(
    line: &str,
    vcd: &mut VCD,
    timestamp: Timestamp,
) -> Result<(), io::Error> {
    let mut parts = line.split_whitespace();
    let value = parts.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Missing value"))?;
    let signal_id = parts.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Missing signal ID"))?;

    if signal_id.len() > 1 {
        return Ok(());
    }

    let index = get_signal_index(signal_id).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid signal ID"))?;
    if index >= vcd.signals.len() {
        return Ok(());
    }

    let signal = &mut vcd.signals[index];
    if signal.value_changes.len() >= VCD_VALUE_CHANGE_COUNT {
        return Ok(());
    }

    let mut value_change = ValueChange {
        timestamp,
        value: [0; VCD_SIGNAL_SIZE],
    };
    value_change.value[..value.len().min(VCD_SIGNAL_SIZE)].copy_from_slice(value.as_bytes());

    signal.value_changes.push(value_change);

    Ok(())
}

fn get_signal_index(s: &str) -> Option<usize> {
    s.bytes().next().map(|b| (b - b'!') as usize).filter(|&id| id < VCD_SIGNAL_COUNT)
}
```