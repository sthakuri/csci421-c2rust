use crate::{parser, throw};
use std::io::{self, Write};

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
    let mut stack = stack::Stack::new();
    let mut pc = 0;

    if let Some(ref mut sbin) = sbin {
        let P = &sbin.codes;

        while pc < P.len() {
            match P[pc] {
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

                    if b == 0 {
                        throw::math_err("division by zero");
                    }
                    if a == i32::MIN && b == -1 {
                        throw::math_err("division by zero");
                    }

                    stack.push(a / b);
                    pc += 1;
                }
                Opcodes::Comp as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();

                    pc += 1;
                    let res = match P[pc] {
                        CompCodes::Eq as u8 => a == b,
                        CompCodes::Neq as u8 => a != b,
                        CompCodes::Lt as u8 => a < b,
                        CompCodes::Le as u8 => a <= b,
                        CompCodes::Gt as u8 => a > b,
                        CompCodes::Ge as u8 => a >= b,
                        _ => {
                            throw::op_err("comparison", P[pc]);
                            false
                        }
                    };
                    stack.push(res as i32);
                    pc += 1;
                }
                Opcodes::Inp as u8 => {
                    pc += 1;
                    match P[pc] {
                        TypeCode::Int as u8 => {
                            let mut input = String::new();
                            print!(">");
                            io::stdout().flush().unwrap();
                            io::stdin().read_line(&mut input).unwrap();
                            let x: i32 = input.trim().parse().unwrap_or_else(|_| {
                                throw::op_err("input type", P[pc]);
                                0
                            });
                            stack.push(x);
                        }
                        TypeCode::Chr as u8 => {
                            let mut input = String::new();
                            print!(">");
                            io::stdout().flush().unwrap();
                            io::stdin().read_line(&mut input).unwrap();
                            let x = input.chars().next().unwrap_or_else(|| {
                                throw::op_err("input type", P[pc]);
                                ' '
                            }) as i32;
                            stack.push(x);
                        }
                        _ => {
                            throw::op_err("input type", P[pc]);
                        }
                    }
                    pc += 1;
                }
                Opcodes::Out as u8 => {
                    pc += 1;
                    match P[pc] {
                        TypeCode::Int as u8 => {
                            let x = stack.pop().unwrap();
                            print!("{}", x);
                        }
                        TypeCode::Chr as u8 => {
                            let x = stack.pop().unwrap();
                            print!("{}", x as u8 as char);
                        }
                        _ => {
                            throw::op_err("output type", P[pc]);
                        }
                    }
                    pc += 1;
                }
                Opcodes::Goto as u8 => {
                    pc += 1;
                    let condition = stack.pop().unwrap();
                    if condition == 1 {
                        pc = P[pc] as usize;
                    } else {
                        pc += 1;
                    }
                }
                Opcodes::Push as u8 => {
                    pc += 1;
                    stack.push(P[pc] as i32);
                    pc += 1;
                }
                Opcodes::Dup as u8 => {
                    let x = stack.pop().unwrap();
                    stack.push(x);
                    stack.push(x);
                    pc += 1;
                }
                _ => {
                    throw::op_err("operation", P[pc]);
                    pc += 1;
                }
            }
        }
    }

    0
}
