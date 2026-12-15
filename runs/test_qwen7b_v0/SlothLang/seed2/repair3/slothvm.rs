use crate::{parser, throw};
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

    if let Some(ref mut program) = *sbin {
        while pc < program.codes.len() {
            match program.codes[pc] {
                Opcodes::Exit => {
                    if stack.is_empty() {
                        break;
                    }
                    return stack.pop().unwrap();
                }
                Opcodes::Add => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a + b);
                    pc += 1;
                }
                Opcodes::Sub => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a - b);
                    pc += 1;
                }
                Opcodes::Mult => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a * b);
                    pc += 1;
                }
                Opcodes::Div => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    if b == 0 {
                        throw::math_err("division by zero");
                    }
                    stack.push(a / b);
                    pc += 1;
                }
                Opcodes::Comp => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    let res = match program.codes[pc + 1] {
                        val if val == CompCodes::Eq as u8 => a == b,
                        val if val == CompCodes::Neq as u8 => a != b,
                        val if val == CompCodes::Lt as u8 => a < b,
                        val if val == CompCodes::Le as u8 => a <= b,
                        val if val == CompCodes::Gt as u8 => a > b,
                        val if val == CompCodes::Ge as u8 => a >= b,
                        _ => throw::op_err("comparison", program.codes[pc + 1]),
                    };
                    stack.push(res as i32);
                    pc += 2;
                }
                Opcodes::Inp => {
                    pc += 1;
                    match program.codes[pc] {
                        val if val == TypeCode::Int as u8 => {
                            print!(">");
                            io::stdout().flush().unwrap();
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).unwrap();
                            let x: i32 = input.trim().parse().unwrap();
                            stack.push(x);
                        }
                        val if val == TypeCode::Chr as u8 => {
                            print!(">");
                            io::stdout().flush().unwrap();
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).unwrap();
                            let x = input.chars().nth(0).unwrap() as i32;
                            stack.push(x);
                        }
                        _ => throw::op_err("input type", program.codes[pc]),
                    }
                    pc += 1;
                }
                Opcodes::Out => {
                    pc += 1;
                    match program.codes[pc] {
                        val if val == TypeCode::Int as u8 => {
                            let x = stack.pop().unwrap();
                            print!("{}", x);
                        }
                        val if val == TypeCode::Chr as u8 => {
                            let x = stack.pop().unwrap();
                            print!("{}", x as u8 as char);
                        }
                        _ => throw::op_err("output type", program.codes[pc]),
                    }
                    pc += 1;
                }
                Opcodes::Goto => {
                    pc += 1;
                    if stack.pop().unwrap() == 1 {
                        pc = program.codes[pc] as usize;
                    } else {
                        pc += 1;
                    }
                }
                Opcodes::Push => {
                    pc += 1;
                    stack.push(program.codes[pc] as i32);
                    pc += 1;
                }
                Opcodes::Dup => {
                    let x = stack.pop().unwrap();
                    stack.push(x);
                    stack.push(x);
                    pc += 1;
                }
                _ => throw::op_err("operation", program.codes[pc]),
            }
        }
    }

    0
}
