### FILE: src/parser.rs
```rust
use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{self, Read};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let mut file = match File::open(filename) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("[ERROR] File could not be opened.");
            return None;
        }
    };

    let num_codes = prog_len(&file);
    let mut byte_code = vec![0u8; num_codes];

    let mut code_num = 0;
    let mut had_token = false;

    let mut line = String::new();
    while let Ok(n) = file.read_line(&mut line) {
        if n == 0 {
            break;
        }

        if line.starts_with('#') || line.trim().is_empty() {
            line.clear();
            continue;
        }

        let mut count = 0;
        let mut current_code = 0u8;

        while count < line.len() {
            let c = line.as_bytes()[count];
            if c == b'#' || c == b'\n' {
                break;
            }

            if &line[count..count+6] == "slothy" {
                byte_code[code_num] = 0x1;
                code_num += 1;
                count += 6;
                had_token = true;
            } else if &line[count..count+5] == "sloth" {
                current_code += 1;
                count += 5;
                had_token = true;
            } else if &line[count..count+3] == "and" {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                count += 3;
                had_token = true;
            } else if &line[count..count+3] == "nap" {
                byte_code[code_num] = 0x0;
                code_num += 1;
                count += 3;
                had_token = true;
            } else {
                count += 1;
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
            had_token = false;
        }

        line.clear();
    }

    Some(SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(program: Option<SlothProgram>) {
    drop(program);
}

pub fn readline(file: &std::fs::File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return None;
    }
    line.pop(); // Remove newline character
    Some(line)
}

pub fn prog_len(file: &std::fs::File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut count = 0;
    let mut buffer = [0; 1024];
    loop {
        let bytes_read = reader.read(&mut buffer).unwrap_or(0);
        if bytes_read == 0 {
            break;
        }
        count += bytes_read;
    }
    file.rewind().expect("Failed to rewind file");
    count * 3
}
```

### FILE: src/sloth.rs
```rust
use crate::{parser, throw, slothvm, stack};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let file_name = &args[1];
    if let Some(mut program) = parser::parse(file_name) {
        let result = slothvm::execute(&mut Some(program));
        println!("Returned: {}", result);
        parser::free_program(Some(program));
    }
}
```

### FILE: src/slothvm.rs
```rust
use crate::{parser, throw};
use crate::stack::Stack;
pub type UByte = u8;

#[derive(Debug)]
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

#[derive(Debug)]
pub enum CompCodes {
    Eq = 0x01,
    Neq = 0x02,
    Lt = 0x03,
    Le = 0x04,
    Gt = 0x05,
    Ge = 0x06,
}

#[derive(Debug)]
pub enum TypeCode {
    Int = 0x01,
    Chr = 0x02,
}

pub struct SlothProgram {
    pub codes: Vec<UByte>,
    pub pc: usize,
}

pub fn execute(sbin: &mut Option<SlothProgram>) -> i32 {
    let mut sbin = sbin.take().unwrap();
    let mut stack = Stack::new();
    let mut pc = 0;

    while pc < sbin.codes.len() {
        match sbin.codes[pc] {
            x if x == Opcodes::Exit as u8 => {
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().unwrap();
            }
            x if x == Opcodes::Add as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
                pc += 1;
            }
            x if x == Opcodes::Sub as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
                pc += 1;
            }
            x if x == Opcodes::Mult as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
                pc += 1;
            }
            x if x == Opcodes::Div as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                if b == 0 || (a == std::i32::MIN && b == -1) {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            x if x == Opcodes::Comp as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                pc += 1;
                let res = match sbin.codes[pc] {
                    x if x == CompCodes::Eq as u8 => a == b,
                    x if x == CompCodes::Neq as u8 => a != b,
                    x if x == CompCodes::Lt as u8 => a < b,
                    x if x == CompCodes::Le as u8 => a <= b,
                    x if x == CompCodes::Gt as u8 => a > b,
                    x if x == CompCodes::Ge as u8 => a >= b,
                    _ => {
                        throw::op_err("comparison", sbin.codes[pc]);
                        return 0;
                    }
                };
                stack.push(res as i32);
                pc += 1;
            }
            x if x == Opcodes::Inp as u8 => {
                pc += 1;
                match sbin.codes[pc] {
                    x if x == TypeCode::Int as u8 => {
                        let mut input = String::new();
                        print!(">");
                        std::io::stdin().read_line(&mut input).unwrap();
                        let x: i32 = input.trim().parse().unwrap_or(0);
                        stack.push(x);
                    }
                    x if x == TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap();
                        let x = input.chars().next().unwrap_or(' ');
                        stack.push(x as i32);
                    }
                    _ => throw::op_err("input type", sbin.codes[pc]),
                }
                pc += 1;
            }
            x if x == Opcodes::Out as u8 => {
                pc += 1;
                match sbin.codes[pc] {
                    x if x == TypeCode::Int as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    }
                    x if x == TypeCode::Chr as u8 => {
                        let x = stack.pop().unwrap() as u8 as char;
                        print!("{}", x);
                    }
                    _ => throw::op_err("output type", sbin.codes[pc]),
                }
                pc += 1;
            }
            x if x == Opcodes::Goto as u8 => {
                pc += 1;
                if stack.pop().unwrap() == 1 {
                    pc = sbin.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            x if x == Opcodes::Push as u8 => {
                pc += 1;
                stack.push(sbin.codes[pc] as i32);
                pc += 1;
            }
            x if x == Opcodes::Dup as u8 => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
                pc += 1;
            }
            _ => {
                throw::op_err("operation", sbin.codes[pc]);
                return 0;
            }
        }
    }

    0
}
```

### FILE: src/stack.rs
```rust
use crate::{parser, throw, slothvm};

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
        let bottom_node = Box::new(ListNode { data: 0, next: None });
        Stack {
            top: Some(bottom_node.clone()),
            bottom: Some(bottom_node),
        }
    }

    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode {
            data: x,
            next: self.top.clone(),
        });
        self.top = Some(new_node);
    }

    pub fn is_empty(&self) -> bool {
        self.top.as_ref().unwrap().next.is_none()
    }

    pub fn pop(&mut self) -> Option<i32> {
        if self.is_empty() {
            return None;
        }
        let popped_node = self.top.take().unwrap();
        self.top = popped_node.next;
        Some(popped_node.data)
    }

    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut current = self.top.as_ref();
        for _ in 0..pos {
            if let Some(node) = current {
                current = node.next.as_ref();
            } else {
                return None;
            }
        }
        current.map(|node| node.data)
    }

    pub fn print(&self) {
        let mut current = self.top.as_ref();
        print!("|");
        while let Some(node) = current {
            if node.next.is_some() {
                print!("{} ", node.data);
            }
            current = node.next.as_ref();
        }
        println!();
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        while !self.is_empty() {
            self.pop();
        }
    }
}
```

### FILE: src/throw.rs
```rust
pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}", msg);
    std::process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    std::process::exit(1);
}
```