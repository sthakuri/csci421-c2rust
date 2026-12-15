use std::collections::VecDeque;
use crate::{parser, throw, slothvm, stack};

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

#[derive(Debug)]
pub struct SlothProgram {
    pub codes: Vec<UByte>,
    pub pc: usize,
}

impl SlothProgram {
    pub fn new() -> Self {
        Self {
            codes: Vec::new(),
            pc: 0,
        }
    }

    pub fn read_byte(&mut self) -> Option<UByte> {
        self.codes.get(self.pc).cloned()
    }

    pub fn advance_pc(&mut self) {
        self.pc += 1;
    }
}

pub fn execute(sbin: &mut Option<SlothProgram>) -> i32 {
    let mut stack = stack::Stack::new();
    if let Some(ref mut program) = sbin {
        loop {
            match program.read_byte() {
                Some(Opcodes::Exit) => {
                    if stack.is_empty() {
                        return 0;
                    }
                    return stack.pop().unwrap();
                }
                Some(Opcodes::Push) => {
                    let value = program.read_byte().unwrap();
                    stack.push(value as i32);
                    program.advance_pc();
                }
                Some(Opcodes::Add) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a + b);
                }
                Some(Opcodes::Sub) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a - b);
                }
                Some(Opcodes::Mult) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a * b);
                }
                Some(Opcodes::Div) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    if b == 0 {
                        throw::math_err("division by zero");
                    }
                    stack.push(a / b);
                }
                Some(Opcodes::Comp) => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    program.advance_pc();
                    match program.read_byte().unwrap() {
                        CompCodes::Eq as u8 => stack.push((a == b) as i32),
                        CompCodes::Neq as u8 => stack.push((a != b) as i32),
                        CompCodes::Lt as u8 => stack.push((a < b) as i32),
                        CompCodes::Le as u8 => stack.push((a <= b) as i32),
                        CompCodes::Gt as u8 => stack.push((a > b) as i32),
                        CompCodes::Ge as u8 => stack.push((a >= b) as i32),
                        _ => throw::op_err("comparison", program.read_byte().unwrap()),
                    }
                    program.advance_pc();
                }
                Some(Opcodes::Inp) => {
                    program.advance_pc();
                    match program.read_byte().unwrap() {
                        TypeCode::Int as u8 => {
                            println!(">");
                            let mut input = String::new();
                            std::io::stdin().read_line(&mut input).unwrap();
                            let value: i32 = input.trim().parse().unwrap();
                            stack.push(value);
                        }
                        TypeCode::Chr as u8 => {
                            println!(">");
                            let mut input = String::new();
                            std::io::stdin().read_line(&mut input).unwrap();
                            let value: char = input.trim().chars().next().unwrap();
                            stack.push(value as i32);
                        }
                        _ => throw::op_err("input type", program.read_byte().unwrap()),
                    }
                    program.advance_pc();
                }
                Some(Opcodes::Out) => {
                    program.advance_pc();
                    match program.read_byte().unwrap() {
                        TypeCode::Int as u8 => {
                            let value = stack.pop().unwrap();
                            print!("{}", value);
                        }
                        TypeCode::Chr as u8 => {
                            let value = stack.pop().unwrap() as u8 as char;
                            print!("{}", value);
                        }
                        _ => throw::op_err("output type", program.read_byte().unwrap()),
                    }
                    program.advance_pc();
                }
                Some(Opcodes::Goto) => {
                    let condition = stack.pop().unwrap();
                    if condition == 1 {
                        program.pc = program.read_byte().unwrap() as usize;
                    } else {
                        program.advance_pc();
                    }
                }
                Some(Opcodes::Dup) => {
                    let value = stack.pop().unwrap();
                    stack.push(value);
                    stack.push(value);
                }
                _ => throw::op_err("operation", program.read_byte().unwrap()),
            }
        }
    }
    0
}
