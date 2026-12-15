mod parser;
mod stack;
mod throw;

use crate::{parser, stack, throw};
use std::rc::Rc;
use std::io::{self, stdout, Write};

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
    pub codes: Rc<Vec<UByte>>,
    pub pc: usize,
}

pub fn execute(sbin: &mut Option<SlothProgram>) -> i32 {
    if let Some(program) = sbin {
        let code = program.codes.clone();
        let mut stack = stack::Stack::new();

        loop {
            match code[program.pc] {
                Opcodes::Exit => {
                    if stack.is_empty() {
                        break;
                    }
                    let result = stack.pop().unwrap();
                    break;
                }
                Opcodes::Push => {
                    program.pc += 1;
                    stack.push(code[program.pc] as i32);
                    program.pc += 1;
                }
                Opcodes::Add => {
                    program.pc += 1;
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a + b);
                    program.pc += 1;
                }
                Opcodes::Sub => {
                    program.pc += 1;
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a - b);
                    program.pc += 1;
                }
                Opcodes::Mult => {
                    program.pc += 1;
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a * b);
                    program.pc += 1;
                }
                Opcodes::Div => {
                    program.pc += 1;
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    if b == 0 {
                        throw::math_err("division by zero");
                    }
                    stack.push(a / b);
                    program.pc += 1;
                }
                Opcodes::Comp => {
                    program.pc += 1;
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    program.pc += 1;
                    match code[program.pc] {
                        val if val == CompCodes::Eq as u8 => stack.push((a == b) as i32),
                        val if val == CompCodes::Neq as u8 => stack.push((a != b) as i32),
                        val if val == CompCodes::Lt as u8 => stack.push((a < b) as i32),
                        val if val == CompCodes::Le as u8 => stack.push((a <= b) as i32),
                        val if val == CompCodes::Gt as u8 => stack.push((a > b) as i32),
                        val if val == CompCodes::Ge as u8 => stack.push((a >= b) as i32),
                        _ => throw::op_err("comparison", code[program.pc]),
                    };
                    program.pc += 1;
                }
                Opcodes::Inp => {
                    program.pc += 1;
                    match code[program.pc] {
                        val if val == TypeCode::Int as u8 => {
                            print!(">");
                            stdout().flush().unwrap();
                            let input = io::stdin().bytes().next().unwrap().unwrap() as i32;
                            stack.push(input);
                        }
                        val if val == TypeCode::Chr as u8 => {
                            print!(">");
                            stdout().flush().unwrap();
                            let input = io::stdin().bytes().next().unwrap().unwrap() as i32;
                            stack.push(input);
                        }
                        _ => throw::op_err("input type", code[program.pc]),
                    };
                    program.pc += 1;
                }
                Opcodes::Out => {
                    program.pc += 1;
                    match code[program.pc] {
                        val if val == TypeCode::Int as u8 => {
                            let output = stack.pop().unwrap();
                            print!("{}", output);
                        }
                        val if val == TypeCode::Chr as u8 => {
                            let output = stack.pop().unwrap() as u8 as char;
                            print!("{}", output);
                        }
                        _ => throw::op_err("output type", code[program.pc]),
                    };
                    program.pc += 1;
                }
                Opcodes::Goto => {
                    program.pc += 1;
                    let condition = stack.pop().unwrap();
                    if condition == 1 {
                        program.pc = code[program.pc] as usize;
                    } else {
                        program.pc += 1;
                    }
                }
                Opcodes::Dup => {
                    program.pc += 1;
                    let value = stack.pop().unwrap();
                    stack.push(value);
                    stack.push(value);
                    program.pc += 1;
                }
                _ => throw::op_err("operation", code[program.pc]),
            }
        }

        stack.pop().unwrap_or_default()
    } else {
        eprintln!("No program to execute.");
        0
    }
}
