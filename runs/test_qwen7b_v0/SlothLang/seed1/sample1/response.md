### FILE: src/parser.rs
```rust
use std::fs::File;
use std::io::{self, Read};
use std::collections::VecDeque;
use crate::{throw, slothvm};
use crate::slothvm::SlothProgram;

fn read_line(file: &mut File) -> io::Result<Option<String>> {
    let mut buffer = String::new();
    match file.read_to_string(&mut buffer)? {
        0 => Ok(None),
        _ => {
            let mut iter = buffer.split('\n');
            let line = iter.next().unwrap_or("").trim().to_string();
            if !iter.as_str().is_empty() {
                file.rewind()?;
            }
            Ok(Some(line))
        },
    }
}

fn parse_file_path(filepath: &str) -> io::Result<File> {
    File::open(filepath).map_err(|e| {
        eprintln!("[ERROR] File could not be opened: {}", e);
        io::Error::new(io::ErrorKind::Other, "File could not be opened")
    })
}

fn parse_line(line: &str) -> Vec<u8> {
    line.chars()
        .filter_map(|c| match c.to_ascii_lowercase() {
            's' if c.is_ascii_uppercase() => Some(0x1),
            's' => Some(0x2),
            'a' => Some(0x0),
            'n' => Some(0x3),
            'p' => Some(0x0),
            _ => None,
        })
        .collect()
}

pub fn parse(filename: &str) -> Option<SlothProgram> {
    let mut file = match parse_file_path(filename) {
        Ok(file) => file,
        Err(_) => return None,
    };

    let mut codes = Vec::new();
    loop {
        if let Some(line) = read_line(&mut file).ok()?.filter(|_| !codes.last().cloned().unwrap_or(0) == 0) {
            codes.extend(parse_line(&line));
        } else {
            break;
        }
    }

    Some(SlothProgram { codes, pc: 0 })
}

pub fn free_program(program: Option<SlothProgram>) {
    drop(program)
}

pub fn readline(file: &File) -> Option<String> {
    let mut buffer = String::with_capacity(100);
    file.read_to_string(&mut buffer).ok()?;
    let line = buffer.trim().to_string();
    Some(line)
}

pub fn prog_len(file: &File) -> usize {
    let mut content = String::new();
    file.read_to_string(&mut content).ok()?;
    content.matches('\n').count() * 3
}
```

### FILE: src/sloth.rs
```rust
use std::env;
use crate::{parser, throw, slothvm, stack};
use crate::slothvm::SlothProgram;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        println!("Usage: sloth <source file>");
        return;
    }
    let filename = &args[1];
    match parser::parse(filename) {
        Some(mut program) => {
            match stack::execute(&mut Some(program)) {
                Ok(result) => println!("Returned: {}", result),
                Err(e) => eprintln!("{}", e),
            }
        }
        None => eprintln!("Failed to parse program"),
    }
}
```

### FILE: src/slothvm.rs
```rust
use std::collections::VecDeque;
use crate::{parser, throw};
use crate::slothvm::{UByte, Opcodes, CompCodes, TypeCode, SlothProgram};
use crate::stack::Stack;

pub fn execute(sbin: &mut Option<SlothProgram>) -> Result<i32, &'static str> {
    let mut program = sbin.take().ok_or("No program to execute")?;
    let mut stack = Stack::new();
    let mut pc = 0;

    while pc < program.codes.len() {
        match program.codes[pc] {
            Opcodes::EXIT => {
                if stack.is_empty() {
                    return Ok(0);
                }
                let result = stack.pop().unwrap_or_default();
                return Ok(result);
            }
            Opcodes::ADD => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a + b);
                pc += 1;
            }
            Opcodes::SUB => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a - b);
                pc += 1;
            }
            Opcodes::MULT => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a * b);
                pc += 1;
            }
            Opcodes::DIV => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                if b == 0 {
                    return Err("Division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            Opcodes::COMP => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                pc += 1;
                match program.codes[pc] {
                    CompCodes::EQ => stack.push((a == b) as i32),
                    CompCodes::NEQ => stack.push((a != b) as i32),
                    CompCodes::LT => stack.push((a < b) as i32),
                    CompCodes::LE => stack.push((a <= b) as i32),
                    CompCodes::GT => stack.push((a > b) as i32),
                    CompCodes::GE => stack.push((a >= b) as i32),
                    _ => return Err("Invalid comparison operation"),
                }
                pc += 1;
            }
            Opcodes::INP => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::INT => {
                        print!(">");
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap_or_default();
                        if let Ok(num) = input.trim().parse::<i32>() {
                            stack.push(num);
                        } else {
                            return Err("Invalid integer input");
                        }
                    }
                    TypeCode::CHR => {
                        print!(">");
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap_or_default();
                        if let Some(chr) = input.trim().chars().next() {
                            stack.push(chr as i32);
                        } else {
                            return Err("Invalid character input");
                        }
                    }
                    _ => return Err("Invalid input type"),
                }
                pc += 1;
            }
            Opcodes::OUT => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::INT => {
                        if let Some(val) = stack.pop() {
                            print!("{}", val);
                        }
                    }
                    TypeCode::CHR => {
                        if let Some(val) = stack.pop() {
                            print!("{}", val as u8 as char);
                        }
                    }
                    _ => return Err("Invalid output type"),
                }
                pc += 1;
            }
            Opcodes::GOTO => {
                if stack.pop() == Some(1) {
                    pc = program.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            Opcodes::PUSH => {
                pc += 1;
                stack.push(program.codes[pc] as i32);
                pc += 1;
            }
            Opcodes::DUP => {
                if let Some(val) = stack.pop() {
                    stack.push(val);
                    stack.push(val);
                }
                pc += 1;
            }
            _ => return Err("Invalid operation"),
        }
    }

    Ok(0)
}
```

### FILE: src/stack.rs
```rust
use crate::{parser, throw, slothvm};
use crate::slothvm::UByte;

struct ListNode {
    data: i32,
    next: Option<Box<ListNode>>,
}

impl ListNode {
    fn new(data: i32) -> Self {
        ListNode { data, next: None }
    }
}

pub struct Stack {
    top: Option<Box<ListNode>>,
    bottom: Option<Box<ListNode>>,
}

impl Stack {
    pub fn new() -> Self {
        Stack {
            top: None,
            bottom: None,
        }
    }

    pub fn push(&mut self, x: i32) {
        let mut node = Box::new(ListNode::new(x));
        if self.top.is_none() {
            self.bottom = Some(node.clone());
        }
        node.next = self.top.take();
        self.top = Some(node);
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
            current = current.and_then(|node| node.next.as_ref());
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
        let mut current = self.top.take();
        while let Some(mut node) = current {
            current = node.next.take();
        }
    }
}
```

### FILE: src/throw.rs
```rust
pub fn math_err(msg: &str) {
    if !msg.is_empty() {
        eprintln!("[ERROR] {}]", msg);
    }
    panic!("Math error");
}

pub fn op_err(type_: &str, code: u8) {
    eprintln!(
        "[ERROR] Invalid {} code: 0x{:02x}",
        type_,
        code
    );
    panic!("Operation error");
}
```