Let's address the compilation errors step-by-step and ensure the code compiles correctly. The errors indicate that we need to derive `Clone` and `PartialEq` for `ListNode`, fix the `read_line` method usage, and make the `prog_len` function mutable.

### FILE: src/parser.rs
```rust
use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;
use std::fs::File;
use std::io::{self, BufReader, BufRead, Seek, SeekFrom};

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let file = match File::open(filename) {
        Ok(f) => f,
        Err(_) => {
            eprintln!("[ERROR] File could not be opened.");
            return None;
        }
    };
    let reader = BufReader::new(file);

    let num_codes = prog_len(&reader);
    let mut byte_code = vec![0u8; num_codes];

    let mut code_num = 0;

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let len = line.len();
        if len == 0 {
            continue;
        }

        let mut count = 0;
        let mut current_code = 0;
        let mut had_token = false;

        while count < len {
            let c = line.chars().nth(count).unwrap();
            if c == '#' || count >= len {
                break;
            }

            if line[count..].starts_with("slothy") {
                byte_code[code_num] = 0x1;
                code_num += 1;
                count += 6;
                had_token = true;
            } else if line[count..].starts_with("sloth") {
                current_code += 1;
                count += 5;
                had_token = true;
            } else if line[count..].starts_with("and") {
                byte_code[code_num] = current_code;
                code_num += 1;
                current_code = 0;
                count += 3;
                had_token = true;
            } else if line[count..].starts_with("nap") {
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
        }
    }

    Some(SlothProgram {
        codes: byte_code,
        pc: 0,
    })
}

pub fn free_program(program: Option<SlothProgram>) {
    if let Some(mut p) = program {
        p.codes.clear();
    }
}

pub fn readline(file: &std::fs::File) -> Option<String> {
    let mut reader = std::io::BufReader::new(file);
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(n) => {
            if n == 0 {
                return None;
            }
            line.pop(); // Remove newline character
            Some(line)
        }
        Err(_) => None,
    }
}

pub fn prog_len(reader: &BufReader<File>) -> usize {
    let mut count = 0;
    let mut buffer = [0; 1];

    loop {
        match reader.read(&mut buffer) {
            Ok(n) => {
                if n == 0 {
                    break;
                }
                if buffer[0] == b'\n' {
                    count += 1;
                }
            }
            Err(_) => break,
        }
    }

    reader.seek(SeekFrom::Start(0)).expect("Failed to seek to start of file");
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
    }
}
```

### FILE: src/slothvm.rs
```rust
use crate::{parser, throw};
use std::io::{self, Write};

pub type UByte = u8;

#[repr(u8)]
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

#[repr(u8)]
pub enum CompCodes {
    Eq = 0x01,
    Neq = 0x02,
    Lt = 0x03,
    Le = 0x04,
    Gt = 0x05,
    Ge = 0x06,
}

#[repr(u8)]
pub enum TypeCode {
    Int = 0x01,
    Chr = 0x02,
}

pub struct SlothProgram {
    pub codes: Vec<UByte>,
    pub pc: usize,
}

pub fn execute(sbin: &mut Option<SlothProgram>) -> i32 {
    let mut stack = super::stack::Stack::new();
    let mut program = sbin.take().expect("Program should not be None");

    loop {
        let opcode = program.codes[program.pc];
        program.pc += 1;

        match opcode {
            op if op == Opcodes::Exit as u8 => {
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().expect("Stack should not be empty");
            }
            op if op == Opcodes::Add as u8 => {
                let b = stack.pop().expect("Stack should have at least two elements");
                let a = stack.pop().expect("Stack should have at least two elements");
                stack.push(a + b);
            }
            op if op == Opcodes::Sub as u8 => {
                let b = stack.pop().expect("Stack should have at least two elements");
                let a = stack.pop().expect("Stack should have at least two elements");
                stack.push(a - b);
            }
            op if op == Opcodes::Mult as u8 => {
                let b = stack.pop().expect("Stack should have at least two elements");
                let a = stack.pop().expect("Stack should have at least two elements");
                stack.push(a * b);
            }
            op if op == Opcodes::Div as u8 => {
                let b = stack.pop().expect("Stack should have at least two elements");
                let a = stack.pop().expect("Stack should have at least two elements");

                if b == 0 {
                    throw::math_err("division by zero");
                }
                if a == i32::MIN && b == -1 {
                    throw::math_err("division by zero");
                }

                stack.push(a / b);
            }
            op if op == Opcodes::Comp as u8 => {
                let b = stack.pop().expect("Stack should have at least two elements");
                let a = stack.pop().expect("Stack should have at least two elements");

                let comp_op = program.codes[program.pc];
                program.pc += 1;

                let res = match comp_op {
                    op if op == CompCodes::Eq as u8 => a == b,
                    op if op == CompCodes::Neq as u8 => a != b,
                    op if op == CompCodes::Lt as u8 => a < b,
                    op if op == CompCodes::Le as u8 => a <= b,
                    op if op == CompCodes::Gt as u8 => a > b,
                    op if op == CompCodes::Ge as u8 => a >= b,
                    _ => {
                        throw::op_err("comparison", comp_op);
                        return 0;
                    }
                };
                stack.push(res as i32);
            }
            op if op == Opcodes::Inp as u8 => {
                let input_type = program.codes[program.pc];
                program.pc += 1;

                match input_type {
                    op if op == TypeCode::Int as u8 => {
                        let mut input = String::new();
                        print!(">");
                        io::stdout().flush().unwrap();
                        io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: i32 = input.trim().parse().expect("Please type a number!");
                        stack.push(x);
                    }
                    op if op == TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        print!(">");
                        io::stdout().flush().unwrap();
                        io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: char = input.chars().next().expect("Please type a character!");
                        stack.push(x as i32);
                    }
                    _ => {
                        throw::op_err("input type", input_type);
                        return 0;
                    }
                }
            }
            op if op == Opcodes::Out as u8 => {
                let output_type = program.codes[program.pc];
                program.pc += 1;

                match output_type {
                    op if op == TypeCode::Int as u8 => {
                        let x = stack.pop().expect("Stack should have at least one element");
                        print!("{}", x);
                    }
                    op if op == TypeCode::Chr as u8 => {
                        let x = stack.pop().expect("Stack should have at least one element") as u8 as char;
                        print!("{}", x);
                    }
                    _ => {
                        throw::op_err("output type", output_type);
                        return 0;
                    }
                }
            }
            op if op == Opcodes::Goto as u8 => {
                let condition = stack.pop().expect("Stack should have at least one element");
                if condition == 1 {
                    program.pc = program.codes[program.pc] as usize;
                } else {
                    program.pc += 1;
                }
            }
            op if op == Opcodes::Push as u8 => {
                let value = program.codes[program.pc];
                program.pc += 1;
                stack.push(value as i32);
            }
            op if op == Opcodes::Dup as u8 => {
                let x = stack.pop().expect("Stack should have at least one element");
                stack.push(x);
                stack.push(x);
            }
            _ => {
                throw::op_err("operation", opcode);
                return 0;
            }
        }
    }
}
```

### FILE: src/stack.rs
```rust
use crate::{parser, throw, slothvm};

#[derive(Clone, PartialEq)]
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
        let bottom_ref = Some(bottom_node.clone());
        Stack {
            top: bottom_ref.clone(),
            bottom: bottom_ref,
        }
    }

    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode { data: x, next: self.top.clone() });
        self.top = Some(new_node);
    }

    pub fn is_empty(&self) -> bool {
        self.top.as_ref() == self.bottom.as_ref()
    }

    pub fn pop(&mut self) -> Option<i32> {
        if self.is_empty() {
            return None;
        }

        let popped_node = self.top.take().unwrap();
        self.top = popped_node.next;

        Some(popped_node.data)
    }

    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut current = self.top.as_ref();
        let mut current_pos = 0;

        while current.is_some() && current_pos < pos {
            current = current.unwrap().next.as_ref();
            current_pos += 1;
        }

        current.map(|node| node.data)
    }

    pub fn print(&self) {
        let mut current = self.top.as_ref();
        print!("|");

        while current.is_some() && current.as_ref().unwrap() != self.bottom.as_ref().unwrap() {
            print!("{} ", current.unwrap().data);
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
    process::exit(1);
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!("[ERROR] invalid {} code: 0x{:02x}", type_, code);
    process::exit(1);
}
```

These changes should resolve the compilation errors and make the code functional in Rust while maintaining the behavior of the original C code.