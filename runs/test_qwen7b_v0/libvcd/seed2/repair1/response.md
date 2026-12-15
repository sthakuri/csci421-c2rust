### FILE: src/vcd.rs
```rust
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const VCD_SIGNAL_COUNT: usize = 32;
const VCD_VALUE_CHANGE_COUNT: usize = 4096;
const VCD_SIGNAL_SIZE: usize = 64;
const VCD_NAME_SIZE: usize = 32;
const VCD_TIME_UNIT_SIZE: usize = 8;
const VCD_VERSION_SIZE: usize = 64;
const VCD_DATE_SIZE: usize = 64;
pub type Timestamp = u32;

#[derive(Debug, Clone, Copy)]
struct ValueChange {
    timestamp: Timestamp,
    value: [u8; VCD_SIGNAL_SIZE],
}

#[derive(Debug)]
struct Signal {
    name: [u8; VCD_NAME_SIZE],
    size: usize,
    value_changes: Vec<ValueChange>,
}

#[derive(Debug)]
struct Timescale {
    unit: [u8; VCD_TIME_UNIT_SIZE],
    scale: usize,
}

#[derive(Debug)]
pub struct VCD {
    signals: Vec<Signal>,
    date: [u8; VCD_DATE_SIZE],
    version: [u8; VCD_VERSION_SIZE],
    timescale: Timescale,
}

impl VCD {
    pub fn read_from_path(path: &str) -> Result<Self, std::io::Error> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let mut vcd = Self::new();
        let mut state = State::BeforeModuleDefinitions;
        let mut current_timestamp = 0;

        for line in reader.lines() {
            let line = line?;
            let mut chars = line.chars();

            if let Some('$') = chars.next() {
                parse_instruction(line.as_bytes(), &mut vcd, &mut state)?;
            } else if let Some('#') = chars.next() {
                current_timestamp = parse_timestamp(line.as_bytes())?;
            } else if isexpression(chars.clone().next().unwrap_or(' ')) {
                reader.rewind()?;
                let mut buffer = String::new();
                reader.read_line(&mut buffer)?;
                parse_assignment(buffer.trim().as_bytes(), &mut vcd, &current_timestamp)?;
            } else if chars.any(|c| c.is_whitespace()) {
                continue;
            } else {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Unexpected character",
                ));
            }
        }

        Ok(vcd)
    }

    pub fn get_signal_by_name(&self, signal_name: &str) -> Option<&Signal> {
        self.signals.iter().find(|s| s.name == *signal_name)
    }

    pub fn new() -> Self {
        Self {
            signals: Vec::with_capacity(VCD_SIGNAL_COUNT),
            date: [0; VCD_DATE_SIZE],
            version: [0; VCD_VERSION_SIZE],
            timescale: Timescale {
                unit: [0; VCD_TIME_UNIT_SIZE],
                scale: 0,
            },
        }
    }
}

impl Signal {
    pub fn get_value_at_timestamp(&self, timestamp: Timestamp) -> Option<&[u8; VCD_SIGNAL_SIZE]> {
        self.value_changes
            .iter()
            .rev()
            .find(|&vc| vc.timestamp <= timestamp)
            .map(|vc| &vc.value)
    }
}

pub const BUFFER_LENGTH: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    BeforeModuleDefinitions,
    InsideTopModule,
    InsideInnerModules,
}

fn parse_instruction(line: &[u8], vcd: &mut VCD, state: &mut State) -> Result<(), std::io::Error> {
    let line_str = std::str::from_utf8(line)?;
    let parts: Vec<&str> = line_str.split_ascii_whitespace().collect();

    if parts.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Empty line",
        ));
    }

    match parts[0] {
        "end" | "dumpvars" | "dumpall" => {}
        "scope" => {
            match *state {
                State::BeforeModuleDefinitions => *state = State::InsideTopModule,
                State::InsideTopModule => *state = State::InsideInnerModules,
                State::InsideInnerModules => {}
            }
            // Skip rest of line
        }
        "upscope" | "enddefinitions" | "comment" => {}
        "var" => {
            if *state == State::InsideInnerModules {
                // Skip rest of line
                return Ok(());
            }

            let signal = &mut vcd.signals[vcd.signals.len()];
            vcd.signals.push(Signal {
                name: [0; VCD_NAME_SIZE],
                size: 0,
                value_changes: Vec::with_capacity(VCD_VALUE_CHANGE_COUNT),
            });

            if parts.len() != 4 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Incorrect number of parts in var line",
                ));
            }

            if let Ok(size) = usize::from_str(parts[1]) {
                signal.size = size;
            } else {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Failed to parse size in var line",
                ));
            }

            if parts[3].len() > VCD_NAME_SIZE {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Signal name too long",
                ));
            }

            signal.name.copy_from_slice(parts[3].as_bytes());

            let index = get_signal_index(signal.name)?;

            if vcd.signals[index].size != 0 {
                // This signal is an alias.
                return Ok(());
            }
        }
        "date" => {
            if parts.len() != 2 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Incorrect number of parts in date line",
                ));
            }

            if parts[1].len() > VCD_DATE_SIZE {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Date string too long",
                ));
            }

            vcd.date.copy_from_slice(parts[1].as_bytes());
        }
        "version" => {
            if parts.len() != 2 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Incorrect number of parts in version line",
                ));
            }

            if parts[1].len() > VCD_VERSION_SIZE {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Version string too long",
                ));
            }

            vcd.version.copy_from_slice(parts[1].as_bytes());
        }
        "timescale" => {
            if parts.len() != 3 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Incorrect number of parts in timescale line",
                ));
            }

            if let Ok(scale) = usize::from_str(parts[1]) {
                if parts[2].len() > VCD_TIME_UNIT_SIZE {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "Timescale unit string too long",
                    ));
                }

                vcd.timescale.scale = scale;
                vcd.timescale.unit.copy_from_slice(parts[2].as_bytes());
            } else {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Failed to parse scale in timescale line",
                ));
            }
        }
        _ => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Unknown instruction",
            ));
        }
    }

    Ok(())
}

fn parse_timestamp(line: &[u8]) -> Result<Timestamp, std::io::Error> {
    let line_str = std::str::from_utf8(line)?;
    if let Ok(timestamp) = line_str.strip_prefix('#').and_then(|s| s.parse()) {
        Ok(timestamp)
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Failed to parse timestamp",
        ))
    }
}

fn parse_assignment(line: &[u8], vcd: &mut VCD, timestamp: &Timestamp) -> Result<(), std::io::Error> {
    let line_str = std::str::from_utf8(line)?;
    let mut parts = line_str.split_ascii_whitespace();
    let value = parts.next().ok_or(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "No value part in assignment line",
    ))?;
    let signal_id = parts.next().ok_or(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "No signal ID part in assignment line",
    ))?;

    if signal_id.len() > 1 {
        return Ok(());
    }

    let index = get_signal_index(signal_id)?;
    if index == usize::MAX || index >= vcd.signals.len() {
        return Ok(());
    }

    let signal = &mut vcd.signals[index];
    signal.value_changes.push(ValueChange {
        timestamp: *timestamp,
        value: value.as_bytes().try_into().map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Value too long",
            )
        })?,
    });

    Ok(())
}

fn get_signal_index(s: &str) -> Result<usize, std::io::Error> {
    if s.len() != 1 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Signal ID must be a single character",
        ));
    }

    let id = s.bytes().next().unwrap() as isize - b'!' as isize;
    if id < 0 || id >= VCD_SIGNAL_COUNT as isize {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Invalid signal ID",
        ));
    }

    Ok(id as usize)
}
```

### FILE: src/vcd.h
```c
#ifndef LIBVCD_VCD_H
#define LIBVCD_VCD_H

#include <stdint.h>
#include <stdio.h>

#define VCD_SIGNAL_COUNT 32
#define VCD_VALUE_CHANGE_COUNT 4096
#define VCD_SIGNAL_SIZE 64
#define VCD_NAME_SIZE 32
#define VCD_TIME_UNIT_SIZE 8
#define VCD_VERSION_SIZE 64
#define VCD_DATE_SIZE 64

typedef uint32_t timestamp_t;

typedef struct {
    timestamp_t timestamp;
    char value[VCD_SIGNAL_SIZE];
} value_change_t;

typedef struct {
    char name[VCD_NAME_SIZE];
    size_t size;
    value_change_t value_changes[VCD_VALUE_CHANGE_COUNT];
    size_t changes_count;
} signal_t;

typedef struct {
    char unit[VCD_TIME_UNIT_SIZE];
    size_t scale;
} timescale_t;

typedef struct {
    size_t signals_count;
    signal_t signals[VCD_SIGNAL_COUNT];
    char date[VCD_DATE_SIZE];
    char version[VCD_VERSION_SIZE];
    timescale_t timescale;
} vcd_t;

vcd_t *vcd_read_from_path(char *path);

signal_t *vcd_get_signal_by_name(vcd_t *vcd, const char *signal_name);

char *vcd_signal_get_value_at_timestamp(signal_t *signal, timestamp_t timestamp);

#endif // LIBVCD_VCD_H
```