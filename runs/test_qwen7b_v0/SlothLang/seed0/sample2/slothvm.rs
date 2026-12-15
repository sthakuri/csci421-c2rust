use crate::{parser, throw};
use crate::parser::SlothProgram;
use crate::stack::Stack;
use std::collections::VecDeque;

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

pub fn execute(mut sbin: Option<SlothProgram>) -> i32 {
    let mut stack = Stack::new();
    let mut pc = 0;
    let mut input_buffer = String::new();

    while let Some(byte_code) = sbin.as_mut().and_then(|prog| prog.codes.get(pc)) {
        pc += 1;

        match byte_code {
            Opcodes::EXIT => {
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().unwrap();
            },
            Opcodes::ADD => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    stack.push(a + b);
                } else {
                    throw::math_err("not enough elements on stack for addition");
                }
            },
            Opcodes::SUB => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    stack.push(a - b);
                } else {
                    throw::math_err("not enough elements on stack for subtraction");
                }
            },
            Opcodes::MULT => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    stack.push(a * b);
                } else {
                    throw::math_err("not enough elements on stack for multiplication");
                }
            },
            Opcodes::DIV => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    if b == 0 {
                        throw::math_err("division by zero");
                    }
                    stack.push(a / b);
                } else {
                    throw::math_err("not enough elements on stack for division");
                }
            },
            Opcodes::COMP => {
                if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                    let next_byte_code = sbin.as_mut().and_then(|prog| prog.codes.get(pc)).copied();
                    pc += 1;
                    match next_byte_code {
                        Some(Opcodes::Eq) => stack.push((a == b) as i32),
                        Some(Opcodes::Neq) => stack.push((a != b) as i32),
                        Some(Opcodes::Lt) => stack.push((a < b) as i32),
                        Some(Opcodes::Le) => stack.push((a <= b) as i32),
                        Some(Opcodes::Gt) => stack.push((a > b) as i32),
                        Some(Opcodes::Ge) => stack.push((a >= b) as i32),
                        _ => throw::op_err("comparison", *byte_code),
                    }
                } else {
                    throw::math_err("not enough elements on stack for comparison");
                }
            },
            Opcodes::INP => {
                let next_byte_code = sbin.as_mut().and_then(|prog| prog.codes.get(pc)).copied();
                pc += 1;
                match next_byte_code {
                    Some(TypeCode::Int) => {
                        println!(">");
                        io::stdin().read_line(&mut input_buffer).expect("Failed to read line");
                        if let Ok(num) = input_buffer.trim().parse::<i32>() {
                            stack.push(num);
                        } else {
                            throw::op_err("input type", *byte_code);
                        }
                    },
                    Some(TypeCode::Chr) => {
                        println!(">");
                        io::stdin().read_line(&mut input_buffer).expect("Failed to read line");
                        if let Some(ch) = input_buffer.chars().next() {
                            stack.push(ch as i32);
                        } else {
                            throw::op_err("input type", *byte_code);
                        }
                    },
                    _ => throw::op_err("input type", *byte_code),
                }
                input_buffer.clear();
            },
            Opcodes::OUT => {
                let next_byte_code = sbin.as_mut().and_then(|prog| prog.codes.get(pc)).copied();
                pc += 1;
                match next_byte_code {
                    Some(TypeCode::Int) => {
                        if let Some(x) = stack.pop() {
                            print!("{}", x);
                        } else {
                            throw::math_err("not enough elements on stack for output");
                        }
                    },
                    Some(TypeCode::Chr) => {
                        if let Some(x) = stack.pop() {
                            print!("{}", (x as u8 as char));
                        } else {
                            throw::math_err("not enough elements on stack for output");
                        }
                    },
                    _ => throw::op_err("output type", *byte_code),
                }
            },
            Opcodes::GOTO => {
                if let Some(target) = stack.pop() {
                    if target == 1 {
                        pc = sbin.as_mut().and_then(|prog| prog.codes.get(pc)).copied().unwrap_or_default() as usize;
                    }
                } else {
                    throw::math_err("not enough elements on stack for goto");
                }
            },
            Opcodes::Push => {
                if let Some(value) = sbin.as_mut().and_then(|prog| prog.codes.get(pc)) {
                    pc += 1;
                    stack.push(*value as i32);
                } else {
                    throw::op_err("push", *byte_code);
                }
            },
            Opcodes::Dup => {
                if let Some(x) = stack.pop() {
                    stack.push(x);
                    stack.push(x);
                } else {
                    throw::math_err("not enough elements on stack for duplication");
                }
            },
            _ => throw::op_err("operation", *byte_code),
        }
    }

    0
}
