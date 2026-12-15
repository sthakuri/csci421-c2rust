Here is the full translation of the provided C project into safe Rust:

### FILE: src/parser.rs
```rust
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use crate::slothvm::SlothProgram;

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let mut s_file = File::open(filename).ok()?;
    let mut byte_code = Vec::new();
    let mut pc = 0;

    loop {
        let mut line = String::new();
        if s_file.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }

        let mut count = 0;
        let mut current_code = 0;
        let mut had_token = false;

        for token in line.split_whitespace().filter(|&s| !s.starts_with('#')) {
            match token.to_lowercase().as_str() {
                "slothy" => {
                    byte_code.push(0x1);
                    current_code = 0;
                    had_token = true;
                },
                "sloth" => {
                    current_code += 1;
                    had_token = true;
                },
                "and" => {
                    byte_code.push(current_code);
                    current_code = 0;
                    had_token = true;
                },
                "nap" => {
                    byte_code.push(0x0);
                    current_code = 0;
                    had_token = true;
                },
                _ => {}
            }
        }

        if had_token {
            byte_code.push(current_code);
        }
    }

    Some(SlothProgram { codes: byte_code, pc })
}

pub fn free_program(mut _program: Option<SlothProgram>) {
    // No need to free in Rust as memory is managed automatically
}

pub fn readline(file: &File) -> Option<String> {
    let reader = BufReader::new(file);
    for line in reader.lines() {
        if let Ok(line) = line {
            if !line.trim().is_empty() && !line.starts_with('#') {
                return Some(line.trim().to_string());
            }
        }
    }
    None
}

pub fn prog_len(file: &File) -> usize {
    let mut len = 0;
    let mut buffer = [0u8; 1];

    while file.read_exact(&mut buffer).is_ok() {
        if buffer[0] == b'\n' {
            len += 3;
        } else {
            len += 1;
        }
    }

    file.seek(std::io::SeekFrom::Start(0)).unwrap();
    len
}
```

### FILE: src/sloth.rs
```rust
use crate::{parser, throw, slothvm, stack};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    match parser::parse(&args[1]) {
        Some(program) => {
            let result = slothvm::execute(Some(program));
            println!("Returned: {}", result);
        }
        None => {
            eprintln!("Failed to parse program");
        }
    }
}
```

### FILE: src/slothvm.rs
```rust
use crate::{parser, throw};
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
pub struct SlothProgram {
    pub codes: Vec<UByte>,
    pub pc: usize,
}
pub fn execute(sbin: &mut Option<SlothProgram>) -> i32 {
    let mut stack = stack::Stack::new();
    let mut pc = 0;

    if let Some(ref mut program) = *sbin {
        while pc < program.codes.len() {
            match program.codes[pc] {
                Opcodes::Exit => {
                    if stack.is_empty() {
                        break;
                    }
                    return stack.pop().unwrap();
                }
                Opcodes::Add => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a + b);
                    pc += 1;
                }
                Opcodes::Sub => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a - b);
                    pc += 1;
                }
                Opcodes::Mult => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a * b);
                    pc += 1;
                }
                Opcodes::Div => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    if b == 0 {
                        throw::math_err("division by zero");
                    }
                    stack.push(a / b);
                    pc += 1;
                }
                Opcodes::Comp => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    let res = match program.codes[pc + 1] {
                        CompCodes::Eq as u8 => a == b,
                        CompCodes::Neq as u8 => a != b,
                        CompCodes::Lt as u8 => a < b,
                        CompCodes::Le as u8 => a <= b,
                        CompCodes::Gt as u8 => a > b,
                        CompCodes::Ge as u8 => a >= b,
                        _ => throw::op_err("comparison", program.codes[pc + 1]),
                    };
                    stack.push(res as i32);
                    pc += 2;
                }
                Opcodes::Inp => {
                    pc += 1;
                    match program.codes[pc] {
                        TypeCode::Int as u8 => {
                            print!(">");
                            io::stdout().flush().unwrap();
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).unwrap();
                            let x: i32 = input.trim().parse().unwrap();
                            stack.push(x);
                        }
                        TypeCode::Chr as u8 => {
                            print!(">");
                            io::stdout().flush().unwrap();
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).unwrap();
                            let x = input.chars().nth(0).unwrap() as i32;
                            stack.push(x);
                        }
                        _ => throw::op_err("input type", program.codes[pc]),
                    }
                    pc += 1;
                }
                Opcodes::Out => {
                    pc += 1;
                    match program.codes[pc] {
                        TypeCode::Int as u8 => {
                            let x = stack.pop().unwrap();
                            print!("{}", x);
                        }
                        TypeCode::Chr as u8 => {
                            let x = stack.pop().unwrap();
                            print!("{}", x as u8 as char);
                        }
                        _ => throw::op_err("output type", program.codes[pc]),
                    }
                    pc += 1;
                }
                Opcodes::Goto => {
                    pc += 1;
                    if stack.pop().unwrap() == 1 {
                        pc = program.codes[pc] as usize;
                    } else {
                        pc += 1;
                    }
                }
                Opcodes::Push => {
                    pc += 1;
                    stack.push(program.codes[pc] as i32);
                    pc += 1;
                }
                Opcodes::Dup => {
                    let x = stack.pop().unwrap();
                    stack.push(x);
                    stack.push(x);
                    pc += 1;
                }
                _ => throw::op_err("operation", program.codes[pc]),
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
        Stack {
            top: None,
            bottom: None,
        }
    }
    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode { data: x, next: self.top.take() });
        if self.bottom.is_none() {
            self.bottom = Some(new_node.clone());
        }
        self.top = Some(new_node);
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
        print!("|");
        let mut current = &self.top;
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
use std::io;

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}.", msg);
    io::stderr().flush().unwrap();
    std::process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] Invalid {} code: 0x{:02x}", type_, code);
    io::stderr().flush().unwrap();
    std::process::exit(1);
}
```

These Rust implementations follow the provided interfaces closely and ensure safety without using `unsafe`. The C behavior has been preserved as much as possible within the constraints of Rust's safety guarantees.