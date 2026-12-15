use crate::{parser, throw, stack};
use crate::stack::Stack;
use crate::slothvm::{UByte, Opcodes, CompCodes, TypeCode};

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

pub fn execute(sbin: &mut Option<SlothProgram>) -> i32 {
    let mut stack = Stack::new();
    let mut pc = 0;
    let program = sbin.as_ref().unwrap();

    loop {
        match program.codes[pc] {
            val if val == Opcodes::Exit as u8 => {
                if stack.is_empty() {
                    return 0;
                }
                let x = stack.pop().unwrap();
                return x;
            }
            val if val == Opcodes::Add as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
                pc += 1;
            }
            val if val == Opcodes::Sub as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
                pc += 1;
            }
            val if val == Opcodes::Mult as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
                pc += 1;
            }
            val if val == Opcodes::Div as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                if b == 0 {
                    throw::math_err("division by zero");
                }
                if a == std::i32::MIN && b == -1 {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            val if val == Opcodes::Comp as u8 => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                pc += 1;
                let res = match program.codes[pc] {
                    val if val == CompCodes::Eq as u8 => a == b,
                    val if val == CompCodes::Neq as u8 => a != b,
                    val if val == CompCodes::Lt as u8 => a < b,
                    val if val == CompCodes::Le as u8 => a <= b,
                    val if val == CompCodes::Gt as u8 => a > b,
                    val if val == CompCodes::Ge as u8 => a >= b,
                    _ => {
                        throw::op_err("comparison", program.codes[pc]);
                        return 0;
                    }
                };
                stack.push(res as i32);
                pc += 1;
            }
            val if val == Opcodes::Inp as u8 => {
                pc += 1;
                match program.codes[pc] {
                    val if val == TypeCode::Int as u8 => {
                        let mut input = String::new();
                        print!(">");
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: i32 = input.trim().parse().expect("Please type a number!");
                        stack.push(x);
                    }
                    val if val == TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        let x: char = input.chars().next().unwrap_or(' ');
                        stack.push(x as i32);
                    }
                    _ => {
                        throw::op_err("input type", program.codes[pc]);
                        return 0;
                    }
                }
                pc += 1;
            }
            val if val == Opcodes::Out as u8 => {
                pc += 1;
                match program.codes[pc] {
                    val if val == TypeCode::Int as u8 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    }
                    val if val == TypeCode::Chr as u8 => {
                        let x = stack.pop().unwrap() as char;
                        print!("{}", x);
                    }
                    _ => {
                        throw::op_err("output type", program.codes[pc]);
                        return 0;
                    }
                }
                pc += 1;
            }
            val if val == Opcodes::Goto as u8 => {
                pc += 1;
                if stack.pop().unwrap() == 1 {
                    pc = program.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            val if val == Opcodes::Push as u8 => {
                pc += 1;
                stack.push(program.codes[pc] as i32);
                pc += 1;
            }
            val if val == Opcodes::Dup as u8 => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
                pc += 1;
            }
            _ => {
                throw::op_err("operation", program.codes[pc]);
                return 0;
            }
        }
    }
}
