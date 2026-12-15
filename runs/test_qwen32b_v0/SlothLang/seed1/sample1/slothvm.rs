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
    let mut stack = stack::Stack::new();
    let mut pc = 0;
    let mut program = sbin.take().unwrap_or_else(|| {
        throw::math_err("No program provided");
        std::process::exit(1);
    });

    loop {
        match program.codes[pc] {
            op if op == Opcodes::Exit as u8 => {
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().unwrap_or_default();
            },
            op if op == Opcodes::Add as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a + b);
                pc += 1;
            },
            op if op == Opcodes::Sub as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a - b);
                pc += 1;
            },
            op if op == Opcodes::Mult as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a * b);
                pc += 1;
            },
            op if op == Opcodes::Div as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();

                if b == 0 || (a == i32::MIN && b == -1) {
                    throw::math_err("division by zero");
                }

                stack.push(a / b);
                pc += 1;
            },
            op if op == Opcodes::Comp as u8 => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                pc += 1;

                let res = match program.codes[pc] {
                    cmp if cmp == CompCodes::Eq as u8 => a == b,
                    cmp if cmp == CompCodes::Neq as u8 => a != b,
                    cmp if cmp == CompCodes::Lt as u8 => a < b,
                    cmp if cmp == CompCodes::Le as u8 => a <= b,
                    cmp if cmp == CompCodes::Gt as u8 => a > b,
                    cmp if cmp == CompCodes::Ge as u8 => a >= b,
                    _ => {
                        throw::op_err("comparison", program.codes[pc]);
                        false
                    }
                };

                stack.push(res as i32);
                pc += 1;
            },
            op if op == Opcodes::Inp as u8 => {
                pc += 1;
                match program.codes[pc] {
                    inp if inp == TypeCode::Int as u8 => {
                        let mut input = String::new();
                        print!(">");
                        std::io::stdin().read_line(&mut input).unwrap();
                        let x: i32 = input.trim().parse().unwrap_or_default();
                        stack.push(x);
                    },
                    inp if inp == TypeCode::Chr as u8 => {
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap();
                        let x = input.chars().next().unwrap_or_default() as i32;
                        stack.push(x);
                    },
                    _ => {
                        throw::op_err("input type", program.codes[pc]);
                    }
                }
                pc += 1;
            },
            op if op == Opcodes::Out as u8 => {
                pc += 1;
                match program.codes[pc] {
                    out if out == TypeCode::Int as u8 => {
                        if let Some(x) = stack.pop() {
                            print!("{}", x);
                        }
                    },
                    out if out == TypeCode::Chr as u8 => {
                        if let Some(x) = stack.pop() {
                            print!("{}", x as u8 as char);
                        }
                    },
                    _ => {
                        throw::op_err("output type", program.codes[pc]);
                    }
                }
                pc += 1;
            },
            op if op == Opcodes::Goto as u8 => {
                pc += 1;
                if stack.pop().unwrap_or_default() == 1 {
                    pc = program.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            },
            op if op == Opcodes::Push as u8 => {
                pc += 1;
                stack.push(program.codes[pc] as i32);
                pc += 1;
            },
            op if op == Opcodes::Dup as u8 => {
                if let Some(x) = stack.pop() {
                    stack.push(x);
                    stack.push(x);
                }
                pc += 1;
            },
            _ => {
                throw::op_err("operation", program.codes[pc]);
            }
        }
    }
}
