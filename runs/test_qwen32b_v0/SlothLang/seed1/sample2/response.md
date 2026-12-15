Let's translate the C project into safe, idiomatic Rust, keeping the public interfaces exactly as specified.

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

    let mut line = String::new();
    let mut code_num = 0;
    let mut current_code = 0;
    let mut had_token = false;

    while let Ok(bytes_read) = file.read_line(&mut line) {
        if bytes_read == 0 {
            break;
        }

        if line.starts_with('#') || line.trim().is_empty() {
            line.clear();
            continue;
        }

        let chars: Vec<char> = line.chars().collect();
        for (count, &c) in chars.iter().enumerate() {
            if c == '#' {
                break;
            }

            if count + 6 <= chars.len() && &chars[count..count + 6] == &['s', 'l', 'o', 't', 'h', 'y'] {
                byte_code[code_num] = 0x1;
                code_num += 1;
                current_code = 0;
                had_token = true;
                line.drain(count..count + 6);
            } else if count + 5 <= chars.len() && &chars[count..count + 5] == &['s', 'l', 'o', 't', 'h'] {
                current_code += 1;
                had_token = true;
                line.drain(count..count + 5);
            } else if count + 3 <= chars.len() && &chars[count..count + 3] == &['a', 'n', 'd'] {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                had_token = true;
                line.drain(count..count + 3);
            } else if count + 3 <= chars.len() && &chars[count..count + 3] == &['n', 'a', 'p'] {
                byte_code[code_num] = 0x0;
                code_num += 1;
                current_code = 0;
                had_token = true;
                line.drain(count..count + 3);
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
            had_token = false;
        }

        line.clear();
    }

    Some(SlothProgram {
        codes: byte_code,
        pc: 0,
    })
}

pub fn free_program(program: Option<SlothProgram>) {
    drop(program);
}

pub fn readline(file: &File) -> Option<String> {
    let mut reader = io::BufReader::new(file);
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(_) => {
            if line.ends_with('\n') {
                line.pop(); // Remove newline character
            }
            Some(line)
        },
        Err(_) => None,
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut reader = io::BufReader::new(file);
    let mut count = 0;
    let mut buffer = [0; 1];
    while let Ok(n) = reader.read(&mut buffer) {
        if n == 0 {
            break;
        }
        if buffer[0] == b'\n' {
            count += 1;
        }
    }
    file.rewind().expect("Unable to rewind file");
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
    } else {
        eprintln!("Failed to parse the file.");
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

    if let Some(ref program) = *sbin {
        let P = &program.codes;

        while pc < P.len() {
            match P[pc] {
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

                    if b == 0 || (a == std::i32::MIN && b == -1) {
                        throw::math_err("division by zero");
                    }

                    stack.push(a / b);
                    pc += 1;
                }
                Opcodes::Comp as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    pc += 1;

                    let res = match P[pc] {
                        CompCodes::Eq as u8 => a == b,
                        CompCodes::Neq as u8 => a != b,
                        CompCodes::Lt as u8 => a < b,
                        CompCodes::Le as u8 => a <= b,
                        CompCodes::Gt as u8 => a > b,
                        CompCodes::Ge as u8 => a >= b,
                        _ => {
                            throw::op_err("comparison", P[pc]);
                            false
                        }
                    };
                    stack.push(res as i32);
                    pc += 1;
                }
                Opcodes::Inp as u8 => {
                    pc += 1;

                    match P[pc] {
                        TypeCode::Int as u8 => {
                            let mut input = String::new();
                            print!(">");
                            io::stdin().read_line(&mut input).expect("Failed to read line");
                            let x: i32 = input.trim().parse().expect("Please type a number!");
                            stack.push(x);
                        }
                        TypeCode::Chr as u8 => {
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).expect("Failed to read line");
                            let x: char = input.chars().next().unwrap();
                            stack.push(x as i32);
                        }
                        _ => throw::op_err("input type", P[pc]),
                    }

                    pc += 1;
                }
                Opcodes::Out as u8 => {
                    pc += 1;

                    match P[pc] {
                        TypeCode::Int as u8 => {
                            let x = stack.pop().unwrap();
                            print!("{}", x);
                        }
                        TypeCode::Chr as u8 => {
                            let x = stack.pop().unwrap() as char;
                            print!("{}", x);
                        }
                        _ => throw::op_err("output type", P[pc]),
                    }

                    pc += 1;
                }
                Opcodes::Goto as u8 => {
                    pc += 1;
                    if stack.pop().unwrap() == 1 {
                        pc = P[pc] as usize;
                    } else {
                        pc += 1;
                    }
                }
                Opcodes::Push as u8 => {
                    pc += 1;
                    stack.push(P[pc] as i32);
                    pc += 1;
                }
                Opcodes::Dup as u8 => {
                    let x = stack.pop().unwrap();
                    stack.push(x);
                    stack.push(x);
                    pc += 1;
                }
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
            next: self.top.take(),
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
        let node = self.top.take().unwrap();
        self.top = node.next;
        Some(node.data)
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
        print!("|");
        let mut current = &self.top;
        while let Some(node) = current {
            if node.next.is_some() {
                print!("{} ", node.data);
            }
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
use std::process;

pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}", msg);
    process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    process::exit(1);
}
```