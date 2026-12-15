### FILE: src/parser.rs
```rust
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn parse(filename: &str) -> Option<slothvm::SlothProgram> {
    let file = File::open(filename).ok()?;
    let reader = BufReader::new(file);
    let mut codes = Vec::new();
    for line in reader.lines() {
        let line = line.ok()?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        for token in line.split_whitespace() {
            match token {
                "slothy" => codes.push(0x1),
                "sloth" => codes.push(0x2),
                "and" => {
                    let code = codes.pop().unwrap_or(0);
                    codes.push(code);
                }
                "nap" => codes.push(0x0),
                _ => {}
            }
        }
    }
    Some(slothvm::SlothProgram { codes, pc: 0 })
}

pub fn free_program(_program: Option<slothvm::SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut buf_reader = BufReader::new(file);
    let mut line = String::new();
    if buf_reader.read_line(&mut line).is_err() {
        return None;
    }
    Some(line)
}

pub fn prog_len(file: &File) -> usize {
    let reader = BufReader::new(file);
    let mut count = 0;
    for _ in reader.lines() {
        count += 1;
    }
    count * 3
}
```

### FILE: src/sloth.rs
```rust
use std::env;
use crate::{parser, throw, slothvm, stack};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        std::process::exit(1);
    }
    let filename = &args[1];
    let program = parser::parse(filename);
    if let Some(program) = program {
        let result = slothvm::execute(&mut Some(program));
        println!("Returned: {}", result);
    } else {
        eprintln!("Failed to parse program");
        std::process::exit(1);
    }
}
```

### FILE: src/slothvm.rs
```rust
use std::collections::VecDeque;
use crate::{parser, throw, slothvm, stack};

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

#[derive(Debug)]
pub struct SlothProgram {
    pub codes: Vec<UByte>,
    pub pc: usize,
}

impl SlothProgram {
    pub fn new() -> Self {
        Self {
            codes: Vec::new(),
            pc: 0,
        }
    }

    pub fn read_byte(&mut self) -> Option<UByte> {
        self.codes.get(self.pc).cloned()
    }

    pub fn advance_pc(&mut self) {
        self.pc += 1;
    }
}

pub fn execute(sbin: &mut Option<SlothProgram>) -> i32 {
    let mut stack = stack::Stack::new();
    if let Some(ref mut program) = sbin {
        loop {
            match program.read_byte() {
                Some(Opcodes::Exit) => {
                    if stack.is_empty() {
                        return 0;
                    }
                    return stack.pop().unwrap();
                }
                Some(Opcodes::Push) => {
                    let value = program.read_byte().unwrap();
                    stack.push(value as i32);
                    program.advance_pc();
                }
                Some(Opcodes::Add) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a + b);
                }
                Some(Opcodes::Sub) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a - b);
                }
                Some(Opcodes::Mult) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a * b);
                }
                Some(Opcodes::Div) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    if b == 0 {
                        throw::math_err("division by zero");
                    }
                    stack.push(a / b);
                }
                Some(Opcodes::Comp) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    program.advance_pc();
                    match program.read_byte().unwrap() {
                        CompCodes::Eq as u8 => stack.push((a == b) as i32),
                        CompCodes::Neq as u8 => stack.push((a != b) as i32),
                        CompCodes::Lt as u8 => stack.push((a < b) as i32),
                        CompCodes::Le as u8 => stack.push((a <= b) as i32),
                        CompCodes::Gt as u8 => stack.push((a > b) as i32),
                        CompCodes::Ge as u8 => stack.push((a >= b) as i32),
                        _ => throw::op_err("comparison", program.read_byte().unwrap()),
                    }
                    program.advance_pc();
                }
                Some(Opcodes::Inp) => {
                    program.advance_pc();
                    match program.read_byte().unwrap() {
                        TypeCode::Int as u8 => {
                            println!(">");
                            let mut input = String::new();
                            std::io::stdin().read_line(&mut input).unwrap();
                            let value: i32 = input.trim().parse().unwrap();
                            stack.push(value);
                        }
                        TypeCode::Chr as u8 => {
                            println!(">");
                            let mut input = String::new();
                            std::io::stdin().read_line(&mut input).unwrap();
                            let value: char = input.trim().chars().next().unwrap();
                            stack.push(value as i32);
                        }
                        _ => throw::op_err("input type", program.read_byte().unwrap()),
                    }
                    program.advance_pc();
                }
                Some(Opcodes::Out) => {
                    program.advance_pc();
                    match program.read_byte().unwrap() {
                        TypeCode::Int as u8 => {
                            let value = stack.pop().unwrap();
                            print!("{}", value);
                        }
                        TypeCode::Chr as u8 => {
                            let value = stack.pop().unwrap() as u8 as char;
                            print!("{}", value);
                        }
                        _ => throw::op_err("output type", program.read_byte().unwrap()),
                    }
                    program.advance_pc();
                }
                Some(Opcodes::Goto) => {
                    let condition = stack.pop().unwrap();
                    if condition == 1 {
                        program.pc = program.read_byte().unwrap() as usize;
                    } else {
                        program.advance_pc();
                    }
                }
                Some(Opcodes::Dup) => {
                    let value = stack.pop().unwrap();
                    stack.push(value);
                    stack.push(value);
                }
                _ => throw::op_err("operation", program.read_byte().unwrap()),
            }
        }
    }
    0
}
```

### FILE: src/stack.rs
```rust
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
        Self {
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
        if let Some(node) = self.top.take() {
            self.top = node.next;
            if self.top.is_none() {
                self.bottom = None;
            }
            Some(node.data)
        } else {
            None
        }
    }

    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut current = self.top.as_ref();
        for _ in 0..pos {
            if let Some(next) = current {
                current = next.next.as_ref();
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
            print!("{} ", node.data);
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
    if !msg.is_empty() {
        eprintln!("[ERROR] {}.", msg);
    }
    std::process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    if !type_.is_empty() {
        eprintln!(
            "[ERROR] invalid {} code: 0x{:02x}",
            type_,
            code
        );
    }
    std::process::exit(1);
}
```