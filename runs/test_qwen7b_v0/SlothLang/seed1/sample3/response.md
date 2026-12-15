### FILE: src/parser.rs
```rust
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
```

### FILE: src/sloth.rs
```rust
use std::env;
use crate::parser;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let filename = &args[1];
    if let Some(program) = parser::parse(filename) {
        let result = parser::execute(Some(program));
        println!("Returned: {}", result);
    } else {
        eprintln!("[ERROR] Failed to parse program.");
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
    let mut program = sbin.take().expect("No program to execute");
    let mut stack = stack::Stack::new();
    let mut pc = 0;

    loop {
        if pc >= program.codes.len() {
            break;
        }

        match program.codes[pc] {
            Opcodes::Exit => {
                if stack.is_empty() {
                    return 0;
                }
                let result = stack.pop().unwrap();
                return result;
            }
            Opcodes::Push => {
                pc += 1;
                stack.push(i32::from(program.codes[pc]));
                pc += 1;
            }
            Opcodes::Add => {
                stack.push(stack.pop().unwrap() + stack.pop().unwrap());
                pc += 1;
            }
            Opcodes::Sub => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
                pc += 1;
            }
            Opcodes::Mult => {
                stack.push(stack.pop().unwrap() * stack.pop().unwrap());
                pc += 1;
            }
            Opcodes::Div => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                if b == 0 || (a == i32::MIN && b == -1) {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            Opcodes::Comp => {
                pc += 1;
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                let res = match program.codes[pc] {
                    CompCodes::Eq => a == b,
                    CompCodes::Neq => a != b,
                    CompCodes::Lt => a < b,
                    CompCodes::Le => a <= b,
                    CompCodes::Gt => a > b,
                    CompCodes::Ge => a >= b,
                    _ => unreachable!(),
                };
                stack.push(if res { 1 } else { 0 });
                pc += 1;
            }
            Opcodes::Inp => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::Int => {
                        print!(">");
                        io::stdout().flush().unwrap();
                        let input = io::stdin().read_line().unwrap();
                        let number: i32 = input.trim().parse().unwrap();
                        stack.push(number);
                    }
                    TypeCode::Chr => {
                        print!(">");
                        io::stdout().flush().unwrap();
                        let input = io::stdin().read_char().unwrap();
                        stack.push(input as i32);
                    }
                    _ => throw::op_err("input type", program.codes[pc]),
                }
                pc += 1;
            }
            Opcodes::Out => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::Int => {
                        print!("{}", stack.pop().unwrap());
                    }
                    TypeCode::Chr => {
                        print!("{}", stack.pop().unwrap() as char);
                    }
                    _ => throw::op_err("output type", program.codes[pc]),
                }
                pc += 1;
            }
            Opcodes::Goto => {
                pc += 1;
                if stack.pop().unwrap() == 1 {
                    pc = usize::from(program.codes[pc]);
                } else {
                    pc += 1;
                }
            }
            Opcodes::Dup => {
                if let Some(value) = stack.pop() {
                    stack.push(value);
                    stack.push(value);
                }
                pc += 1;
            }
            _ => throw::op_err("operation", program.codes[pc]),
        }
    }

    0
}
```

### FILE: src/stack.rs
```rust
use crate::{parser, throw};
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
        let mut count = pos;
        while current.is_some() && count > 0 {
            current = current.unwrap().next.as_ref();
            count -= 1;
        }
        current.map(|node| node.data)
    }

    pub fn print(&self) {
        print!("|");
        let mut current = self.top.as_ref();
        while current.is_some() {
            print!("{} ", current.unwrap().data);
            current = current.unwrap().next.as_ref();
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
    eprintln!("[ERROR] {})", msg);
    io::stderr().flush().unwrap();
    std::process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    io::stderr().flush().unwrap();
    std::process::exit(1);
}
```