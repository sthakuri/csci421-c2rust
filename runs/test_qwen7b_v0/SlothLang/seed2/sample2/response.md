### FILE: src/parser.rs
```rust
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
```

### FILE: src/sloth.rs
```rust
use std::env;
use crate::parser;
use crate::slothvm::execute;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let filename = &args[1];
    match parser::parse(filename) {
        Some(program) => {
            let result = execute(&mut Some(program));
            println!("Returned: {}", result);
        },
        None => eprintln!("Failed to parse program"),
    }
}
```

### FILE: src/slothvm.rs
```rust
use crate::throw;
use crate::stack::Stack;
use crate::slothvm::{UByte, Opcodes, CompCodes, TypeCode, SlothProgram};

pub fn execute(sbin: &mut Option<SlothProgram>) -> i32 {
    let mut stack = Stack::new();
    let mut pc = 0;

    if let Some(ref mut sbin) = *sbin {
        let P = &sbin.codes;

        let mut run = true;
        while run {
            match P[pc] {
                Opcodes::EXIT as u8 => {
                    if stack.is_empty() {
                        return 0;
                    } else {
                        return stack.pop().unwrap();
                    }
                },
                Opcodes::ADD as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a + b);
                    pc += 1;
                },
                Opcodes::SUB as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a - b);
                    pc += 1;
                },
                Opcodes::MULT as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a * b);
                    pc += 1;
                },
                Opcodes::DIV as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    if b == 0 {
                        throw::math_err("division by zero");
                    } else if a == i32::MIN && b == -1 {
                        throw::math_err("division by zero");
                    } else {
                        stack.push(a / b);
                    }
                    pc += 1;
                },
                Opcodes::COMP as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    pc += 1;
                    match P[pc] {
                        CompCodes::EQ as u8 => stack.push((a == b) as i32),
                        CompCodes::NEQ as u8 => stack.push((a != b) as i32),
                        CompCodes::LT as u8 => stack.push((a < b) as i32),
                        CompCodes::LE as u8 => stack.push((a <= b) as i32),
                        CompCodes::GT as u8 => stack.push((a > b) as i32),
                        CompCodes::GE as u8 => stack.push((a >= b) as i32),
                        _ => throw::op_err("comparison", P[pc]),
                    };
                    pc += 1;
                },
                Opcodes::INP as u8 => {
                    pc += 1;
                    match P[pc] {
                        TypeCode::INT as u8 => {
                            print!("> ");
                            io::stdout().flush().unwrap();
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).unwrap();
                            let x: i32 = input.trim().parse().unwrap();
                            stack.push(x);
                        },
                        TypeCode::CHR as u8 => {
                            print!("> ");
                            io::stdout().flush().unwrap();
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).unwrap();
                            let x = input.trim().chars().next().unwrap() as i32;
                            stack.push(x);
                        },
                        _ => throw::op_err("input type", P[pc]),
                    }
                    pc += 1;
                },
                Opcodes::OUT as u8 => {
                    pc += 1;
                    match P[pc] {
                        TypeCode::INT as u8 => {
                            print!("{}", stack.pop().unwrap());
                        },
                        TypeCode::CHR as u8 => {
                            print!("{}", stack.pop().unwrap() as u8 as char);
                        },
                        _ => throw::op_err("output type", P[pc]),
                    }
                    pc += 1;
                },
                Opcodes::GOTO as u8 => {
                    pc += 1;
                    if stack.pop().unwrap() == 1 {
                        pc = P[pc] as usize;
                    } else {
                        pc += 1;
                    }
                },
                Opcodes::PUSH as u8 => {
                    pc += 1;
                    stack.push(P[pc] as i32);
                    pc += 1;
                },
                Opcodes::DUP as u8 => {
                    if let Some(top) = stack.peek(0) {
                        stack.push(*top);
                    }
                    pc += 1;
                },
                _ => throw::op_err("operation", P[pc]),
            }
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

impl fmt::Display for ListNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.data)
    }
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
        let new_top = Box::new(ListNode {
            data: x,
            next: self.top.take(),
        });
        self.top = Some(new_top);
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
        if self.is_empty() {
            println!("|");
        } else {
            let mut current = self.top.as_ref();
            print!("|");
            while let Some(node) = current {
                print!("{} ", node);
                current = node.next.as_ref();
            }
            println!();
        }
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
use std::process;

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}",
               if msg.is_empty() {
                   "Math error".to_string()
               } else {
                   format!("Math error: {}", msg)
               });

    process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] Invalid {} code: 0x{:02x}",
               type_,
               code);

    process::exit(1);
}
```