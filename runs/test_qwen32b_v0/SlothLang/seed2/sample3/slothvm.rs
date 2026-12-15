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
    let mut stack = stack::Stack::new();
    let mut pc = 0;
    let mut program = sbin.take().unwrap();

    loop {
        let opcode = program.codes[pc];
        match opcode {
            op if op == Opcodes::Exit as u8 => {
                if stack.is_empty() {
                    break;
                }
                return stack.pop().unwrap();
            }
            op if op == Opcodes::Add as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
                pc += 1;
            }
            op if op == Opcodes::Sub as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
                pc += 1;
            }
            op if op == Opcodes::Mult as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
                pc += 1;
            }
            op if op == Opcodes::Div as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                if b == 0 || (a == i32::MIN && b == -1) {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            op if op == Opcodes::Comp as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                pc += 1;
                let comp_op = program.codes[pc];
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
                pc += 1;
            }
            op if op == Opcodes::Inp as u8 => {
                pc += 1;
                let input_type = program.codes[pc];
                match input_type {
                    op if op == TypeCode::Int as u8 => {
                        print!(">");
                        io::stdout().flush().unwrap();
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();
                        let x: i32 = input.trim().parse().unwrap();
                        stack.push(x);
                    }
                    op if op == TypeCode::Chr as u8 => {
                        print!(">");
                        io::stdout().flush().unwrap();
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();
                        let x: char = input.chars().next().unwrap();
                        stack.push(x as i32);
                    }
                    _ => {
                        throw::op_err("input type", input_type);
                        return 0;
                    }
                }
                pc += 1;
            }
            op if op == Opcodes::Out as u8 => {
                pc += 1;
                let output_type = program.codes[pc];
                match output_type {
                    op if op == TypeCode::Int as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    }
                    op if op == TypeCode::Chr as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x as char);
                    }
                    _ => {
                        throw::op_err("output type", output_type);
                        return 0;
                    }
                }
                pc += 1;
            }
            op if op == Opcodes::Goto as u8 => {
                pc += 1;
                if stack.pop().unwrap() == 1 {
                    pc = program.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            op if op == Opcodes::Push as u8 => {
                pc += 1;
                let val = program.codes[pc];
                stack.push(val as i32);
                pc += 1;
            }
            op if op == Opcodes::Dup as u8 => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
                pc += 1;
            }
            _ => {
                throw::op_err("operation", opcode);
                return 0;
            }
        }
    }

    0
}
