use crate::{parser, throw};
use std::collections::VecDeque;
use std::convert::TryInto;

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

#[derive(Debug)]
pub struct SlothProgram {
    pub codes: Vec<UByte>,
    pub pc: usize,
}

pub fn execute(mut sbin: Option<SlothProgram>) -> i32 {
    let mut stack = Stack::new();
    let mut pc = 0;

    while pc < sbin.as_ref().unwrap().codes.len() {
        let opcode = sbin.as_mut().unwrap().codes[pc];
        pc += 1;

        match opcode.try_into() {
            Ok(Opcodes::Exit) => {
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().unwrap();
            },
            Ok(Opcodes::Push) => {
                let val = sbin.as_ref().unwrap().codes[pc] as i32;
                stack.push(val);
                pc += 1;
            },
            Ok(Opcodes::Add) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
            },
            Ok(Opcodes::Sub) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
            },
            Ok(Opcodes::Mult) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
            },
            Ok(Opcodes::Div) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                if b == 0 {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
            },
            Ok(Opcodes::Comp) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                let cmp_op = sbin.as_ref().unwrap().codes[pc];
                pc += 1;
                match cmp_op.try_into() {
                    Ok(CompCodes::Eq) => stack.push((a == b) as i32),
                    Ok(CompCodes::Neq) => stack.push((a != b) as i32),
                    Ok(CompCodes::Lt) => stack.push((a < b) as i32),
                    Ok(CompCodes::Le) => stack.push((a <= b) as i32),
                    Ok(CompCodes::Gt) => stack.push((a > b) as i32),
                    Ok(CompCodes::Ge) => stack.push((a >= b) as i32),
                    Err(_) => throw::op_err("comparison", cmp_op),
                }
            },
            Ok(Opcodes::Inp) => {
                let input_type = sbin.as_ref().unwrap().codes[pc];
                pc += 1;
                match input_type {
                    TypeCode::Int as u8 => {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).expect("Failed to read line");
                        if let Ok(num) = input.trim().parse::<i32>() {
                            stack.push(num);
                        } else {
                            throw::op_err("input type", input_type);
                        }
                    },
                    TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).expect("Failed to read line");
                        if let Some(ch) = input.trim().chars().next() {
                            stack.push(ch as i32);
                        } else {
                            throw::op_err("input type", input_type);
                        }
                    },
                    _ => throw::op_err("input type", input_type),
                }
            },
            Ok(Opcodes::Out) => {
                let output_type = sbin.as_ref().unwrap().codes[pc];
                pc += 1;
                match output_type {
                    TypeCode::Int as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    },
                    TypeCode::Chr as u8 => {
                        let x = stack.pop().unwrap() as u8 as char;
                        print!("{}", x);
                    },
                    _ => throw::op_err("output type", output_type),
                }
            },
            Ok(Opcodes::Goto) => {
                if stack.pop().unwrap() == 1 {
                    pc = sbin.as_ref().unwrap().codes[pc] as usize;
                } else {
                    pc += 1;
                }
            },
            Ok(Opcodes::Dup) => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
            },
            Err(_) => throw::op_err("operation", opcode),
        }
    }

    0
}
