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
