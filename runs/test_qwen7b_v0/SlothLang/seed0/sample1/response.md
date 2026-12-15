### FILE: src/parser.rs

```rust
use std::fs::File;
use std::io::{BufRead, BufReader};
use crate::slothvm::SlothProgram;

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = File::open(filename).ok()?;
    let mut reader = BufReader::new(file);
    let mut codes = Vec::new();

    loop {
        let line = reader.lines().next()?.unwrap();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        for token in tokens {
            match token.to_lowercase().as_str() {
                "slothy" => codes.push(0x1),
                "sloth" => {
                    codes.push(codes.last().cloned().unwrap_or(0) + 1)
                },
                "and" => {
                    codes.push(codes.pop().unwrap());
                },
                "nap" => codes.push(0x0),
                _ => {}
            }
        }
        if codes.iter().all(|&x| x == 0) {
            break;
        }
    }

    Some(SlothProgram { codes })
}

pub fn free_program(_program: Option<SlothProgram>) {}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    Some(line.trim_end_matches('\n').to_string())
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = BufReader::new(file);
    let mut count = 0;

    while let Ok(Some(byte)) = reader.bytes().next() {
        if byte == b'\n' {
            count += 1;
        }
    }

    count * 3
}
```

### FILE: src/sloth.rs

```rust
mod parser;
mod slothvm;
mod stack;
mod throw;

use parser::parse;
use slothvm::execute;
use stack::Stack;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let program = parse(&args[1]).expect("Failed to parse program");
    let mut stack = Stack::new();
    let result = execute(&mut Some(program), &mut stack);
    println!("Returned: {}", result);
}
```

### FILE: src/slothvm.rs

```rust
mod parser;
mod stack;
mod throw;

use parser::SlothProgram;
use stack::Stack;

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
}

pub fn execute(sbin: &mut Option<SlothProgram>, stack: &mut Stack) -> i32 {
    let mut pc = 0;
    let mut program = sbin.take().unwrap();

    while pc < program.codes.len() {
        match Opcodes::from_u8(program.codes[pc]) {
            Some(Opcodes::Exit) => {
                if stack.is_empty() {
                    break;
                }
                return stack.pop().unwrap();
            },
            Some(Opcodes::Push) => {
                stack.push(program.codes[pc + 1] as i32);
                pc += 2;
            },
            Some(Opcodes::Add) => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    stack.push(a + b);
                }
                pc += 1;
            },
            Some(Opcodes::Sub) => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    stack.push(a - b);
                }
                pc += 1;
            },
            Some(Opcodes::Mult) => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    stack.push(a * b);
                }
                pc += 1;
            },
            Some(Opcodes::Div) => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    if b == 0 {
                        panic!("Division by zero");
                    }
                    stack.push(a / b);
                }
                pc += 1;
            },
            Some(Opcodes::Comp) => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    let opcode = Opcodes::from_u8(program.codes[pc + 1]).unwrap();
                    pc += 2;
                    let result = match opcode {
                        Opcodes::Eq => a == b,
                        Opcodes::Neq => a != b,
                        Opcodes::Lt => a < b,
                        Opcodes::Le => a <= b,
                        Opcodes::Gt => a > b,
                        Opcodes::Ge => a >= b,
                        _ => unreachable!(),
                    };
                    stack.push(result as i32);
                }
            },
            Some(Opcodes::Inp) => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::Int as u8 => {
                        let input: i32 = io::stdin().read_line().unwrap().trim().parse().unwrap();
                        stack.push(input);
                    },
                    TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();
                        let input = input.trim().chars().next().unwrap() as i32;
                        stack.push(input);
                    },
                    _ => unreachable!(),
                }
                pc += 1;
            },
            Some(Opcodes::Out) => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::Int as u8 => {
                        print!("{}", stack.pop().unwrap());
                    },
                    TypeCode::Chr as u8 => {
                        print!("{}", stack.pop().unwrap() as u8 as char);
                    },
                    _ => unreachable!(),
                }
                pc += 1;
            },
            Some(Opcodes::Goto) => {
                if let Some(target) = stack.pop() {
                    if target == 1 {
                        pc = program.codes[pc + 1] as usize;
                    } else {
                        pc += 2;
                    }
                }
            },
            Some(Opcodes::Dup) => {
                if let Some(x) = stack.pop() {
                    stack.push(x);
                    stack.push(x);
                }
                pc += 1;
            },
            None => {
                panic!("Invalid operation");
            }
        }
    }

    stack.pop().unwrap_or_default()
}
```

### FILE: src/stack.rs

```rust
mod parser;
mod throw;
mod slothvm;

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
        let mut current = self.top.as_ref();
        let mut count = 0;

        while let Some(node) = current {
            if count == pos {
                return Some(node.data);
            }
            current = node.next.as_ref();
            count += 1;
        }

        None
    }

    pub fn print(&self) {
        let mut current = self.top.as_ref();
        print!("|");
        while let Some(node) = current {
            print!("{} ", node.data);
            current = node.next.as_ref();
        }
        println!("\n");
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        while !self.is_empty() {
            self.pop();
        }
    }
}

impl fmt::Debug for Stack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "|")?;
        let mut current = self.top.as_ref();
        while let Some(node) = current {
            write!(f, "{} ", node.data)?;
            current = node.next.as_ref();
        }
        write!(f, "\n")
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
    eprintln!("[ERROR] Invalid {} code: 0x{:02X}", type_, code);
    std::process::exit(1);
}
```