use crate::{parser, throw};
use crate::stack::Stack;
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
    let mut sbin = sbin.take().unwrap();
    let mut stack = Stack::new();
    let mut pc = 0;

    while pc < sbin.codes.len() {
        match sbin.codes[pc] {
            x if x == Opcodes::Exit as u8 => {
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().unwrap();
            }
            x if x == Opcodes::Add as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
                pc += 1;
            }
            x if x == Opcodes::Sub as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
                pc += 1;
            }
            x if x == Opcodes::Mult as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
                pc += 1;
            }
            x if x == Opcodes::Div as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                if b == 0 || (a == std::i32::MIN && b == -1) {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            x if x == Opcodes::Comp as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                pc += 1;
                let res = match sbin.codes[pc] {
                    x if x == CompCodes::Eq as u8 => a == b,
                    x if x == CompCodes::Neq as u8 => a != b,
                    x if x == CompCodes::Lt as u8 => a < b,
                    x if x == CompCodes::Le as u8 => a <= b,
                    x if x == CompCodes::Gt as u8 => a > b,
                    x if x == CompCodes::Ge as u8 => a >= b,
                    _ => {
                        throw::op_err("comparison", sbin.codes[pc]);
                        return 0;
                    }
                };
                stack.push(res as i32);
                pc += 1;
            }
            x if x == Opcodes::Inp as u8 => {
                pc += 1;
                match sbin.codes[pc] {
                    x if x == TypeCode::Int as u8 => {
                        let mut input = String::new();
                        print!(">");
                        std::io::stdin().read_line(&mut input).unwrap();
                        let x: i32 = input.trim().parse().unwrap_or(0);
                        stack.push(x);
                    }
                    x if x == TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap();
                        let x = input.chars().next().unwrap_or(' ');
                        stack.push(x as i32);
                    }
                    _ => throw::op_err("input type", sbin.codes[pc]),
                }
                pc += 1;
            }
            x if x == Opcodes::Out as u8 => {
                pc += 1;
                match sbin.codes[pc] {
                    x if x == TypeCode::Int as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    }
                    x if x == TypeCode::Chr as u8 => {
                        let x = stack.pop().unwrap() as u8 as char;
                        print!("{}", x);
                    }
                    _ => throw::op_err("output type", sbin.codes[pc]),
                }
                pc += 1;
            }
            x if x == Opcodes::Goto as u8 => {
                pc += 1;
                if stack.pop().unwrap() == 1 {
                    pc = sbin.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            x if x == Opcodes::Push as u8 => {
                pc += 1;
                stack.push(sbin.codes[pc] as i32);
                pc += 1;
            }
            x if x == Opcodes::Dup as u8 => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
                pc += 1;
            }
            _ => {
                throw::op_err("operation", sbin.codes[pc]);
                return 0;
            }
        }
    }

    0
}
