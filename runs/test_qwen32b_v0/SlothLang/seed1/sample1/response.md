### FILE: src/parser.rs
```rust
use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{self, Read, BufRead};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = File::open(filename).map_err(|_| {
        eprintln!("[ERROR] File could not be opened.");
        throw::math_err("Failed to open file");
    }).ok()?;
    
    let num_codes = prog_len(&file);
    let mut byte_code = vec![0; num_codes];

    let mut code_num = 0;
    let mut had_token = false;

    for line in io::BufReader::new(file).lines() {
        let line = line.unwrap_or_default();
        let mut count = 0;
        let mut current_code = 0;

        while count < line.len() {
            match &line[count..] {
                s if s.starts_with("slothy") => {
                    byte_code[code_num] = 0x1;
                    code_num += 1;
                    count += 6;
                    had_token = true;
                },
                s if s.starts_with("sloth") => {
                    current_code += 1;
                    count += 5;
                    had_token = true;
                },
                s if s.starts_with("and") => {
                    byte_code[code_num] = current_code;
                    code_num += 1;
                    current_code = 0;
                    count += 3;
                    had_token = true;
                },
                s if s.starts_with("nap") => {
                    byte_code[code_num] = 0x0;
                    code_num += 1;
                    count += 3;
                    had_token = true;
                },
                _ => {
                    count += 1;
                }
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
            had_token = false;
        }
    }

    Some(SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory management is handled automatically by the ownership system.
    // There is no need to explicitly free the program as it will be dropped when it goes out of scope.
}

pub fn readline(_file: &std::fs::File) -> Option<String> {
    // This function is not used in the provided C code, so it's left unimplemented.
    // If needed, it can be implemented using BufReader and reading lines.
    unimplemented!()
}

pub fn prog_len(file: &std::fs::File) -> usize {
    let reader = io::BufReader::new(file);
    reader.lines().count() * 3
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
    let mut program = parser::parse(file_name).unwrap_or_else(|| {
        eprintln!("Failed to parse the program.");
        std::process::exit(1);
    });

    let result = slothvm::execute(&mut Some(program));
    println!("Returned: {}", result);
    // No need to call free_program as Rust handles memory automatically.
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
    let mut stack = stack::Stack::new();
    let mut pc = 0;
    let mut program = sbin.take().unwrap_or_else(|| {
        throw::math_err("No program provided");
        std::process::exit(1);
    });

    loop {
        match program.codes[pc] {
            op if op == Opcodes::Exit as u8 => {
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().unwrap_or_default();
            },
            op if op == Opcodes::Add as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a + b);
                pc += 1;
            },
            op if op == Opcodes::Sub as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a - b);
                pc += 1;
            },
            op if op == Opcodes::Mult as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a * b);
                pc += 1;
            },
            op if op == Opcodes::Div as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();

                if b == 0 || (a == i32::MIN && b == -1) {
                    throw::math_err("division by zero");
                }

                stack.push(a / b);
                pc += 1;
            },
            op if op == Opcodes::Comp as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                pc += 1;

                let res = match program.codes[pc] {
                    cmp if cmp == CompCodes::Eq as u8 => a == b,
                    cmp if cmp == CompCodes::Neq as u8 => a != b,
                    cmp if cmp == CompCodes::Lt as u8 => a < b,
                    cmp if cmp == CompCodes::Le as u8 => a <= b,
                    cmp if cmp == CompCodes::Gt as u8 => a > b,
                    cmp if cmp == CompCodes::Ge as u8 => a >= b,
                    _ => {
                        throw::op_err("comparison", program.codes[pc]);
                        false
                    }
                };

                stack.push(res as i32);
                pc += 1;
            },
            op if op == Opcodes::Inp as u8 => {
                pc += 1;
                match program.codes[pc] {
                    inp if inp == TypeCode::Int as u8 => {
                        let mut input = String::new();
                        print!(">");
                        std::io::stdin().read_line(&mut input).unwrap();
                        let x: i32 = input.trim().parse().unwrap_or_default();
                        stack.push(x);
                    },
                    inp if inp == TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap();
                        let x = input.chars().next().unwrap_or_default() as i32;
                        stack.push(x);
                    },
                    _ => {
                        throw::op_err("input type", program.codes[pc]);
                    }
                }
                pc += 1;
            },
            op if op == Opcodes::Out as u8 => {
                pc += 1;
                match program.codes[pc] {
                    out if out == TypeCode::Int as u8 => {
                        if let Some(x) = stack.pop() {
                            print!("{}", x);
                        }
                    },
                    out if out == TypeCode::Chr as u8 => {
                        if let Some(x) = stack.pop() {
                            print!("{}", x as u8 as char);
                        }
                    },
                    _ => {
                        throw::op_err("output type", program.codes[pc]);
                    }
                }
                pc += 1;
            },
            op if op == Opcodes::Goto as u8 => {
                pc += 1;
                if stack.pop().unwrap_or_default() == 1 {
                    pc = program.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            },
            op if op == Opcodes::Push as u8 => {
                pc += 1;
                stack.push(program.codes[pc] as i32);
                pc += 1;
            },
            op if op == Opcodes::Dup as u8 => {
                if let Some(x) = stack.pop() {
                    stack.push(x);
                    stack.push(x);
                }
                pc += 1;
            },
            _ => {
                throw::op_err("operation", program.codes[pc]);
            }
        }
    }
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
        let bottom = Some(Box::new(ListNode { data: 0, next: None }));
        Stack { top: bottom.clone(), bottom }
    }

    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode { data: x, next: self.top.take() });
        self.top = Some(new_node);
    }

    pub fn is_empty(&self) -> bool {
        self.top.as_ref().map_or(true, |node| node.next.is_none())
    }

    pub fn pop(&mut self) -> Option<i32> {
        if self.is_empty() {
            None
        } else {
            let node = self.top.take().unwrap();
            self.top = node.next;
            Some(node.data)
        }
    }

    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut current = self.top.as_ref();
        for _ in 0..pos {
            current = current.and_then(|node| node.next.as_ref());
        }
        current.map(|node| node.data)
    }

    pub fn print(&self) {
        print!("|");
        let mut current = self.top.as_ref();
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