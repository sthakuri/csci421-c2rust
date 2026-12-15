### FILE: src/parser.rs
```rust
use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{self, BufRead};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = match File::open(filename) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("[ERROR] File could not be opened.");
            return None;
        }
    };

    let num_codes = prog_len(&file);
    let mut byte_code = vec![0; num_codes];

    let mut code_num = 0;
    let mut current_code = 0;
    let mut had_token = false;

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap();
        let mut count = 0;

        if line.is_empty() {
            continue;
        }

        let chars: Vec<char> = line.chars().collect();
        while count < chars.len() {
            let c = chars[count];

            if c == '#' {
                break;
            }

            if count + 6 <= chars.len() && &chars[count..count + 6] == &['s', 'l', 'o', 't', 'h', 'y'] {
                byte_code[code_num] = 0x1;
                code_num += 1;
                count += 6;
                had_token = true;
            } else if count + 5 <= chars.len() && &chars[count..count + 5] == &['s', 'l', 'o', 't', 'h'] {
                current_code += 1;
                count += 5;
                had_token = true;
            } else if count + 3 <= chars.len() && &chars[count..count + 3] == &['a', 'n', 'd'] {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                count += 3;
                had_token = true;
            } else if count + 3 <= chars.len() && &chars[count..count + 3] == &['n', 'a', 'p'] {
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
    }

    Some(SlothProgram {
        codes: byte_code,
        pc: 0,
    })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory management is handled by the ownership system, so no explicit free is necessary.
}

pub fn readline(_file: &File) -> Option<String> {
    // Not implemented as it's not used in the final program flow.
    None
}

pub fn prog_len(file: &File) -> usize {
    let reader = io::BufReader::new(file);
    reader.lines().count() * 3
}
```

### FILE: src/sloth.rs
```rust
use crate::{parser, throw, slothvm};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        return;
    }

    let file_name = &args[1];
    let mut program = match parser::parse(file_name) {
        Some(p) => p,
        None => return,
    };

    let result = slothvm::execute(&mut Some(program));
    println!("Returned: {}", result);
    // No need to explicitly free the program as Rust handles memory management.
}
```

### FILE: src/slothvm.rs
```rust
use crate::{parser, throw};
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
    let mut sbin = sbin.take().expect("No program provided");
    let mut stack = stack::Stack::new();
    let mut pc = sbin.pc;
    let codes = &sbin.codes;

    loop {
        match codes[pc] {
            Opcodes::Exit as u8 => {
                if stack.is_empty() {
                    return 0;
                }
                let x = stack.pop().unwrap();
                return x;
            }
            Opcodes::Add as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
                pc += 1;
            }
            Opcodes::Sub as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
                pc += 1;
            }
            Opcodes::Mult as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
                pc += 1;
            }
            Opcodes::Div as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                if b == 0 || (a == i32::MIN && b == -1) {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            Opcodes::Comp as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                pc += 1;
                let res = match codes[pc] {
                    CompCodes::Eq as u8 => a == b,
                    CompCodes::Neq as u8 => a != b,
                    CompCodes::Lt as u8 => a < b,
                    CompCodes::Le as u8 => a <= b,
                    CompCodes::Gt as u8 => a > b,
                    CompCodes::Ge as u8 => a >= b,
                    _ => {
                        throw::op_err("comparison", codes[pc]);
                        return 0;
                    }
                };
                stack.push(res as i32);
                pc += 1;
            }
            Opcodes::Inp as u8 => {
                pc += 1;
                match codes[pc] {
                    TypeCode::Int as u8 => {
                        let mut input = String::new();
                        print!("> ");
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: i32 = input.trim().parse().expect("Please enter a number");
                        stack.push(x);
                    }
                    TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: char = input.chars().next().expect("Please enter a character");
                        stack.push(x as i32);
                    }
                    _ => throw::op_err("input type", codes[pc]),
                }
                pc += 1;
            }
            Opcodes::Out as u8 => {
                pc += 1;
                match codes[pc] {
                    TypeCode::Int as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    }
                    TypeCode::Chr as u8 => {
                        let x = stack.pop().unwrap() as u8 as char;
                        print!("{}", x);
                    }
                    _ => throw::op_err("output type", codes[pc]),
                }
                pc += 1;
            }
            Opcodes::Goto as u8 => {
                pc += 1;
                let condition = stack.pop().unwrap();
                if condition == 1 {
                    pc = codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            Opcodes::Push as u8 => {
                pc += 1;
                stack.push(codes[pc] as i32);
                pc += 1;
            }
            Opcodes::Dup as u8 => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
                pc += 1;
            }
            _ => throw::op_err("operation", codes[pc]),
        }
    }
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
        let bottom = Some(Box::new(ListNode { data: 0, next: None }));
        Stack {
            top: bottom.clone(),
            bottom,
        }
    }

    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode {
            data: x,
            next: self.top.take(),
        });
        self.top = Some(new_node);
    }

    pub fn is_empty(&self) -> bool {
        self.top.as_ref() == self.bottom.as_ref()
    }

    pub fn pop(&mut self) -> Option<i32> {
        if self.is_empty() {
            return None;
        }

        let popped_node = self.top.take()?;
        self.top = popped_node.next;
        Some(popped_node.data)
    }

    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut current = self.top.as_ref();
        for _ in 0..pos {
            current = current?.next.as_ref();
        }
        current.map(|node| node.data)
    }

    pub fn print(&self) {
        print!("|");
        let mut current = self.top.as_ref();
        while current.as_ref() != self.bottom.as_ref() {
            print!("{} ", current.as_ref().unwrap().data);
            current = current.unwrap().next.as_ref();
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
use std::process;

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}", msg);
    process::exit(136); // SIGFPE in Unix-like systems is typically 8, but Rust doesn't allow us to raise signals directly, so we exit with a code that indicates a math error.
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    process::exit(132); // SIGILL in Unix-like systems is typically 4, but Rust doesn't allow us to raise signals directly, so we exit with a code that indicates an illegal instruction.
}
```