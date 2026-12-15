### FILE: src/parser.rs
```rust
use std::fs::File;
use std::io::{BufRead, BufReader};
use crate::throw;
use crate::slothvm::{SlothProgram, UByte};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = File::open(filename).map_err(|_| throw::math_err("Could not open file"))?;
    let reader = BufReader::new(file);
    let mut codes = Vec::new();
    for line in reader.lines() {
        let line = line.map_err(|_| throw::math_err("Error reading file"))?;
        if line.trim().starts_with('#') || line.is_empty() {
            continue;
        }
        let mut current_code = 0;
        let mut had_token = false;
        let line = line.replace(' ', "");
        for token in line.split(':').filter_map(|token| token.parse::<u8>().ok()) {
            if had_token {
                codes.push(current_code);
                had_token = false;
            }
            match token {
                0x1 => current_code |= 0x1,
                0x2 => current_code <<= 1,
                0x4 => codes.push(current_code),
                _ => throw::op_err("operation", token),
            }
            had_token = true;
        }
        if had_token {
            codes.push(current_code);
        }
    }
    Some(SlothProgram { codes, pc: 0 })
}

pub fn free_program(program: Option<SlothProgram>) {
    drop(program);
}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    Some(line)
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = BufReader::new(file);
    let mut count = 0;
    loop {
        let mut buffer = [0; 1024];
        let bytes_read = reader.read(&mut buffer).unwrap_or(0);
        if bytes_read == 0 {
            break;
        }
        count += bytes_read.count_ones() as usize;
    }
    count * 3
}
```

### FILE: src/sloth.rs
```rust
use std::env;
use crate::{parser, throw, slothvm::SlothProgram};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        throw::math_err("Usage: sloth <source file>");
        return;
    }
    match parser::parse(&args[1]) {
        Some(program) => {
            let result = parser::execute(Some(program));
            println!("Returned: {}", result);
        },
        None => (),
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
    if let Some(ref mut program) = *sbin {
        let mut stack = stack::Stack::new();
        let mut pc = 0;
        let codes = &program.codes;
        let mut run = true;
        while run {
            match codes.get(pc) {
                Some(&opcode @ (Opcodes::Exit | Opcodes::Add | Opcodes::Sub |
                               Opcodes::Mult | Opcodes::Div | Opcodes::Comp |
                               Opcodes::Inp | Opcodes::Out | Opcodes::Goto |
                               Opcodes::Dup)) => {
                    match opcode {
                        Opcodes::Exit => {
                            if stack.is_empty() {
                                return stack.pop().unwrap_or_default();
                            }
                            return stack.pop().unwrap();
                        },
                        Opcodes::Push => {
                            pc += 1;
                            stack.push(codes[pc] as i32);
                            pc += 1;
                        },
                        Opcodes::Add => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            stack.push(a + b);
                            pc += 1;
                        },
                        Opcodes::Sub => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            stack.push(a - b);
                            pc += 1;
                        },
                        Opcodes::Mult => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            stack.push(a * b);
                            pc += 1;
                        },
                        Opcodes::Div => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            if b == 0 || (a == i32::MIN && b == -1) {
                                throw::math_err("division by zero");
                            }
                            stack.push(a / b);
                            pc += 1;
                        },
                        Opcodes::Comp => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            pc += 1;
                            let comp_code = codes[pc];
                            let result = match comp_code {
                                CompCodes::Eq as u8 => a == b,
                                CompCodes::Neq as u8 => a != b,
                                CompCodes::Lt as u8 => a < b,
                                CompCodes::Le as u8 => a <= b,
                                CompCodes::Gt as u8 => a > b,
                                CompCodes::Ge as u8 => a >= b,
                                _ => {
                                    throw::op_err("comparison", comp_code);
                                    false
                                },
                            };
                            stack.push(result as i32);
                            pc += 1;
                        },
                        Opcodes::Inp => {
                            pc += 1;
                            match codes[pc] {
                                TypeCode::Int as u8 => {
                                    print!(">");
                                    io::stdout().flush().unwrap();
                                    let input = io::stdin().read_line().unwrap();
                                    let x = input.trim().parse::<i32>().unwrap();
                                    stack.push(x);
                                },
                                TypeCode::Chr as u8 => {
                                    print!(">");
                                    io::stdout().flush().unwrap();
                                    let input = io::stdin().bytes().next().unwrap().unwrap();
                                    stack.push(input as i32);
                                },
                                _ => throw::op_err("input type", codes[pc]),
                            }
                            pc += 1;
                        },
                        Opcodes::Out => {
                            pc += 1;
                            match codes[pc] {
                                TypeCode::Int as u8 => {
                                    print!("{}", stack.pop().unwrap());
                                },
                                TypeCode::Chr as u8 => {
                                    print!("{}", stack.pop().unwrap() as u8 as char);
                                },
                                _ => throw::op_err("output type", codes[pc]),
                            }
                            pc += 1;
                        },
                        Opcodes::Goto => {
                            pc += 1;
                            if stack.pop().unwrap() == 1 {
                                pc = codes[pc] as usize;
                            } else {
                                pc += 1;
                            }
                        },
                        Opcodes::Dup => {
                            let x = stack.pop().unwrap();
                            stack.push(x);
                            stack.push(x);
                            pc += 1;
                        },
                        _ => unreachable!(),
                    }
                },
                _ => {
                    throw::op_err("operation", codes[pc]);
                    run = false;
                },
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
        current.as_ref().map(|node| node.data)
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
        while !self.is_empty() {
            self.pop();
        }
    }
}
```

### FILE: src/throw.rs
```rust
use std::io::{self, Write};

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}", msg);
    io::stderr().flush().unwrap();
    process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    io::stderr().flush().unwrap();
    process::exit(1);
}
```