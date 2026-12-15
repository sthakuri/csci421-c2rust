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
    let mut sbin = sbin.take().expect("No program provided");
    let mut stack = stack::Stack::new();
    let mut pc = sbin.pc;
    let codes = &sbin.codes;

    loop {
        match codes[pc] {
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
                if b == 0 || (a == i32::MIN && b == -1) {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            Opcodes::Comp as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                pc += 1;
                let res = match codes[pc] {
                    CompCodes::Eq as u8 => a == b,
                    CompCodes::Neq as u8 => a != b,
                    CompCodes::Lt as u8 => a < b,
                    CompCodes::Le as u8 => a <= b,
                    CompCodes::Gt as u8 => a > b,
                    CompCodes::Ge as u8 => a >= b,
                    _ => {
                        throw::op_err("comparison", codes[pc]);
                        return 0;
                    }
                };
                stack.push(res as i32);
                pc += 1;
            }
            Opcodes::Inp as u8 => {
                pc += 1;
                match codes[pc] {
                    TypeCode::Int as u8 => {
                        let mut input = String::new();
                        print!("> ");
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: i32 = input.trim().parse().expect("Please enter a number");
                        stack.push(x);
                    }
                    TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: char = input.chars().next().expect("Please enter a character");
                        stack.push(x as i32);
                    }
                    _ => throw::op_err("input type", codes[pc]),
                }
                pc += 1;
            }
            Opcodes::Out as u8 => {
                pc += 1;
                match codes[pc] {
                    TypeCode::Int as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    }
                    TypeCode::Chr as u8 => {
                        let x = stack.pop().unwrap() as u8 as char;
                        print!("{}", x);
                    }
                    _ => throw::op_err("output type", codes[pc]),
                }
                pc += 1;
            }
            Opcodes::Goto as u8 => {
                pc += 1;
                let condition = stack.pop().unwrap();
                if condition == 1 {
                    pc = codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            Opcodes::Push as u8 => {
                pc += 1;
                stack.push(codes[pc] as i32);
                pc += 1;
            }
            Opcodes::Dup as u8 => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
                pc += 1;
            }
            _ => throw::op_err("operation", codes[pc]),
        }
    }
}
