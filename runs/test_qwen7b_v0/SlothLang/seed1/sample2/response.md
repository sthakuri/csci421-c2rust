### FILE: src/parser.rs
```rust
use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;

pub fn parse(filename: &str) -> Option<slothvm::SlothProgram> {
    let mut file = File::open(filename).map_err(|_| io::Error::new(io::ErrorKind::Other, "File could not be opened"))?;
    let mut content = String::new();
    file.read_to_string(&mut content).map_err(|_| io::Error::new(io::ErrorKind::Other, "Failed to read file"))?;

    let num_codes = content.chars().filter(|&c| c == '\n').count() * 3;
    let mut byte_code = vec![0u8; num_codes];

    let lines: Vec<&str> = content.lines().collect();
    let mut code_num = 0;

    for line in lines {
        if line.trim().starts_with('#') || line.trim().is_empty() {
            continue;
        }

        let mut current_code = 0;
        let mut had_token = false;

        for word in line.split_whitespace() {
            match word.to_lowercase().as_str() {
                "slothy" => {
                    byte_code[code_num] = slothvm::Opcodes::Exit as u8;
                    code_num += 1;
                    had_token = true;
                },
                "sloth" => {
                    current_code |= 0x01;
                },
                "and" => {
                    byte_code[code_num] = current_code;
                    code_num += 1;
                    current_code = 0;
                    had_token = true;
                },
                "nap" => {
                    byte_code[code_num] = slothvm::Opcodes::Exit as u8;
                    code_num += 1;
                    had_token = true;
                },
                _ => {}
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
        }
    }

    Some(slothvm::SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(_program: Option<slothvm::SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut buffer = String::new();
    if reader.read_line(&mut buffer).is_ok() {
        Some(buffer.trim_end_matches('\n').to_string())
    } else {
        None
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut buffer = String::new();
    let mut count = 0;
    while reader.read_line(&mut buffer).is_ok() {
        if !buffer.trim().starts_with('#') && !buffer.trim().is_empty() {
            count += 1;
        }
        buffer.clear();
    }
    count * 3
}
```

### FILE: src/sloth.rs
```rust
use crate::{parser, slothvm};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let filename = &args[1];
    if let Some(program) = parser::parse(filename) {
        let result = slothvm::execute(Some(program));
        println!("Returned: {}", result);
    }
}
```

### FILE: src/slothvm.rs
```rust
use crate::{parser, throw};
use std::collections::VecDeque;
use std::convert::TryInto;

pub type UByte = u8;
pub enum Opcodes {
    Exit = 0x00,
    Push = 0x01,
    Add = 0x02,
    Sub = 0x03,
    Mult = 0x04,
    Div = 0x05,
    Comp = 0x06,
    Inp = 0x07,
    Out = 0x08,
    Goto = 0x09,
    Dup = 0x0A,
}
pub enum CompCodes {
    Eq = 0x01,
    Neq = 0x02,
    Lt = 0x03,
    Le = 0x04,
    Gt = 0x05,
    Ge = 0x06,
}
pub enum TypeCode {
    Int = 0x01,
    Chr = 0x02,
}

#[derive(Debug)]
pub struct SlothProgram {
    pub codes: Vec<UByte>,
    pub pc: usize,
}

pub fn execute(mut sbin: Option<SlothProgram>) -> i32 {
    let mut stack = Stack::new();
    let mut pc = 0;

    while pc < sbin.as_ref().unwrap().codes.len() {
        let opcode = sbin.as_mut().unwrap().codes[pc];
        pc += 1;

        match opcode.try_into() {
            Ok(Opcodes::Exit) => {
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().unwrap();
            },
            Ok(Opcodes::Push) => {
                let val = sbin.as_ref().unwrap().codes[pc] as i32;
                stack.push(val);
                pc += 1;
            },
            Ok(Opcodes::Add) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
            },
            Ok(Opcodes::Sub) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
            },
            Ok(Opcodes::Mult) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
            },
            Ok(Opcodes::Div) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                if b == 0 {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
            },
            Ok(Opcodes::Comp) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                let cmp_op = sbin.as_ref().unwrap().codes[pc];
                pc += 1;
                match cmp_op.try_into() {
                    Ok(CompCodes::Eq) => stack.push((a == b) as i32),
                    Ok(CompCodes::Neq) => stack.push((a != b) as i32),
                    Ok(CompCodes::Lt) => stack.push((a < b) as i32),
                    Ok(CompCodes::Le) => stack.push((a <= b) as i32),
                    Ok(CompCodes::Gt) => stack.push((a > b) as i32),
                    Ok(CompCodes::Ge) => stack.push((a >= b) as i32),
                    Err(_) => throw::op_err("comparison", cmp_op),
                }
            },
            Ok(Opcodes::Inp) => {
                let input_type = sbin.as_ref().unwrap().codes[pc];
                pc += 1;
                match input_type {
                    TypeCode::Int as u8 => {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).expect("Failed to read line");
                        if let Ok(num) = input.trim().parse::<i32>() {
                            stack.push(num);
                        } else {
                            throw::op_err("input type", input_type);
                        }
                    },
                    TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).expect("Failed to read line");
                        if let Some(ch) = input.trim().chars().next() {
                            stack.push(ch as i32);
                        } else {
                            throw::op_err("input type", input_type);
                        }
                    },
                    _ => throw::op_err("input type", input_type),
                }
            },
            Ok(Opcodes::Out) => {
                let output_type = sbin.as_ref().unwrap().codes[pc];
                pc += 1;
                match output_type {
                    TypeCode::Int as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    },
                    TypeCode::Chr as u8 => {
                        let x = stack.pop().unwrap() as u8 as char;
                        print!("{}", x);
                    },
                    _ => throw::op_err("output type", output_type),
                }
            },
            Ok(Opcodes::Goto) => {
                if stack.pop().unwrap() == 1 {
                    pc = sbin.as_ref().unwrap().codes[pc] as usize;
                } else {
                    pc += 1;
                }
            },
            Ok(Opcodes::Dup) => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
            },
            Err(_) => throw::op_err("operation", opcode),
        }
    }

    0
}
```

### FILE: src/stack.rs
```rust
use crate::{parser, throw, slothvm};
use std::fmt;

pub struct ListNode {
    pub data: i32,
    pub next: Option<Box<ListNode>>,
}

pub struct Stack {
    pub top: Option<Box<ListNode>>,
    pub bottom: Option<Box<ListNode>>,
}

impl Stack {
    pub fn new() -> Self {
        Stack {
            top: None,
            bottom: None,
        }
    }

    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode { data: x, next: self.top.take() });
        self.top = Some(new_node);
        if self.bottom.is_none() {
            self.bottom = self.top.clone();
        }
    }

    pub fn is_empty(&self) -> bool {
        self.top.is_none()
    }

    pub fn pop(&mut self) -> Option<i32> {
        self.top.take().map(|node| {
            self.top = node.next;
            if self.top.is_none() {
                self.bottom = None;
            }
            node.data
        })
    }

    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut current = &self.top;
        for _ in 0..pos {
            if let Some(node) = current {
                current = &node.next;
            } else {
                return None;
            }
        }
        current.map(|node| node.data)
    }

    pub fn print(&self) {
        let mut current = &self.top;
        print!("|");
        while let Some(node) = current {
            print!("{} ", node.data);
            current = &node.next;
        }
        println!();
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        while let Some(_) = self.pop() {}
    }
}
```

### FILE: src/throw.rs
```rust
pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}.", msg);
    std::process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    std::process::exit(1);
}
```