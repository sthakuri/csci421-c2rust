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
    let mut current_code = 0u8;
    let mut had_token = false;

    while let Some(read_line) = readline(&file) {
        if read_line.is_empty() {
            continue;
        }

        for c in read_line.chars().take_while(|&c| c != '#' && !c.is_whitespace()) {
            match &read_line[line.len()..line.len() + 6] {
                "slothy" => {
                    byte_code[code_num] = 0x1;
                    code_num += 1;
                    current_code = 0;
                    had_token = true;
                    line.drain(..6);
                },
                _ => (),
            };
            match &read_line[line.len()..line.len() + 5] {
                "sloth" => {
                    current_code += 1;
                    had_token = true;
                    line.drain(..5);
                },
                _ => (),
            };
            match &read_line[line.len()..line.len() + 3] {
                "and" => {
                    byte_code[code_num] = current_code;
                    code_num += 1;
                    current_code = 0;
                    had_token = true;
                    line.drain(..3);
                },
                "nap" => {
                    byte_code[code_num] = 0x0;
                    code_num += 1;
                    current_code = 0;
                    had_token = true;
                    line.drain(..3);
                },
                _ => (),
            };
            if !had_token {
                line.remove(0);
            } else {
                had_token = false;
            }
        }

        if had_token {
            byte_code[code_num] = current_code;
            code_num += 1;
            current_code = 0;
        }
    }

    Some(SlothProgram { codes: byte_code, pc: 0 })
}

pub fn free_program(_program: Option<SlothProgram>) {
    // In Rust, memory is automatically managed, so there's no need to manually free the program.
}

pub fn readline(file: &File) -> Option<String> {
    let mut line = String::new();
    match file.read_line(&mut line) {
        Ok(n) if n == 0 => None, // End of file
        Ok(_) => Some(line.trim_end().to_string()),
        Err(_) => None,
    }
}

pub fn prog_len(file: &File) -> usize {
    let mut len = 0;
    let mut reader = io::BufReader::new(file);
    let mut buffer = String::new();
    while let Ok(n) = reader.read_line(&mut buffer) {
        if n == 0 {
            break;
        }
        len += 3;
        buffer.clear();
    }
    // Reset the file cursor to the beginning
    file.seek(io::SeekFrom::Start(0)).expect("Failed to seek to start of file");
    len
}
```

### FILE: src/sloth.rs
```rust
use crate::{parser, throw, slothvm, stack};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: sloth <source file>");
        process::exit(1);
    }

    let file_name = &args[1];
    let mut program = parser::parse(file_name).unwrap_or_else(|| {
        process::exit(1);
    });

    let result = slothvm::execute(&mut Some(program));
    println!("Returned: {}", result);
    // `program` goes out of scope here and is automatically freed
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
    let mut program = sbin.take().unwrap();

    loop {
        match program.codes[pc] {
            Opcodes::Exit as u8 => {
                if stack.is_empty() {
                    break;
                }
                let x = stack.pop().unwrap();
                return x;
            }
            Opcodes::Push as u8 => {
                pc += 1;
                stack.push(program.codes[pc] as i32);
                pc += 1;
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

                if b == 0 {
                    throw::math_err("division by zero");
                }
                if a == i32::MIN && b == -1 {
                    throw::math_err("division by zero");
                }

                stack.push(a / b);
                pc += 1;
            }
            Opcodes::Comp as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();

                pc += 1;
                let res = match program.codes[pc] {
                    CompCodes::Eq as u8 => a == b,
                    CompCodes::Neq as u8 => a != b,
                    CompCodes::Lt as u8 => a < b,
                    CompCodes::Le as u8 => a <= b,
                    CompCodes::Gt as u8 => a > b,
                    CompCodes::Ge as u8 => a >= b,
                    _ => {
                        throw::op_err("comparison", program.codes[pc]);
                        false
                    }
                };
                stack.push(res as i32);
                pc += 1;
            }
            Opcodes::Inp as u8 => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::Int as u8 => {
                        let mut input = String::new();
                        print!(">");
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: i32 = input.trim().parse().expect("Please enter a number!");
                        stack.push(x);
                    }
                    TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        print!(">");
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: char = input.chars().next().unwrap_or(' ');
                        stack.push(x as i32);
                    }
                    _ => {
                        throw::op_err("input type", program.codes[pc]);
                    }
                }
                pc += 1;
            }
            Opcodes::Out as u8 => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::Int as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    }
                    TypeCode::Chr as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x as char);
                    }
                    _ => {
                        throw::op_err("output type", program.codes[pc]);
                    }
                }
                pc += 1;
            }
            Opcodes::Goto as u8 => {
                pc += 1;
                if stack.pop().unwrap() == 1 {
                    pc = program.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            Opcodes::Dup as u8 => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
                pc += 1;
            }
            _ => {
                throw::op_err("operation", program.codes[pc]);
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
        let bottom = Box::new(ListNode { data: 0, next: None });
        Stack {
            top: Some(bottom.clone()),
            bottom: Some(bottom),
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
        self.top.as_ref().map_or(true, |t| t.next.is_none())
    }

    pub fn pop(&mut self) -> Option<i32> {
        if self.is_empty() {
            return None;
        }
        let top_node = self.top.take().unwrap();
        self.top = top_node.next;
        Some(top_node.data)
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
        while let Some(_) = self.pop() {}
    }
}
```

### FILE: src/throw.rs
```rust
pub fn math_err(msg: &str) {
    eprintln!("[ERROR] {}", msg);
    std::process::abort();
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    std::process::abort();
}
```