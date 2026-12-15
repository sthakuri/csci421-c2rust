use crate::{parser, throw, stack};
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
    if let Some(ref mut program) = *sbin {
        let mut stack = stack::Stack::new();
        let mut pc = program.pc;

        while pc < program.codes.len() {
            match program.codes[pc] {
                Opcodes::EXIT => {
                    if stack.is_empty() {
                        *sbin = None;
                        return 0;
                    }
                    return stack.pop().unwrap();
                },
                Opcodes::ADD => {
                    if stack.len() < 2 { throw::op_err("operation", 0x02); }
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a + b);
                },
                Opcodes::SUB => {
                    if stack.len() < 2 { throw::op_err("operation", 0x03); }
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a - b);
                },
                Opcodes::MULT => {
                    if stack.len() < 2 { throw::op_err("operation", 0x04); }
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a * b);
                },
                Opcodes::DIV => {
                    if stack.len() < 2 { throw::op_err("operation", 0x05); }
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    if b == 0 {
                        throw::math_err("division by zero");
                    }
                    stack.push(a / b);
                },
                Opcodes::COMP => {
                    if stack.len() < 2 { throw::op_err("operation", 0x06); }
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
                        _ => throw::op_err("comparison", program.codes[pc]),
                    };
                    stack.push(res as i32);
                },
                Opcodes::INP => {
                    pc += 1;
                    match program.codes[pc] {
                        val if val == TypeCode::Int as u8 => {
                            let mut input = String::new();
                            std::io::stdin().read_line(&mut input).unwrap();
                            let x: i32 = input.trim().parse().unwrap();
                            stack.push(x);
                        },
                        val if val == TypeCode::Chr as u8 => {
                            let mut input = String::new();
                            std::io::stdin().read_line(&mut input).unwrap();
                            let x = input.chars().next().unwrap() as i32;
                            stack.push(x);
                        },
                        _ => throw::op_err("input type", program.codes[pc]),
                    }
                },
                Opcodes::OUT => {
                    pc += 1;
                    match program.codes[pc] {
                        val if val == TypeCode::Int as u8 => {
                            let x = stack.pop().unwrap();
                            print!("{}", x);
                        },
                        val if val == TypeCode::Chr as u8 => {
                            let x = stack.pop().unwrap() as u8 as char;
                            print!("{}", x);
                        },
                        _ => throw::op_err("output type", program.codes[pc]),
                    }
                },
                Opcodes::GOTO => {
                    if stack.pop().unwrap() == 1 {
                        pc = program.codes[pc + 1] as usize;
                    } else {
                        pc += 2;
                    }
                },
                Opcodes::PUSH => {
                    pc += 1;
                    stack.push(program.codes[pc] as i32);
                },
                Opcodes::DUP => {
                    if stack.is_empty() { throw::op_err("operation", 0x0A); }
                    let x = stack.pop().unwrap();
                    stack.push(x);
                    stack.push(x);
                },
                _ => throw::op_err("operation", program.codes[pc]),
            }
            pc += 1;
        }
    }
    0
}
