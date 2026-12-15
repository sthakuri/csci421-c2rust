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
    if let Some(ref mut program) = *sbin {
        let mut stack = stack::Stack::new();
        let mut pc = 0;
        let codes = &program.codes;
        let mut run = true;
        while run {
            match codes.get(pc) {
                Some(&opcode @ (Opcodes::Exit | Opcodes::Add | Opcodes::Sub |
                               Opcodes::Mult | Opcodes::Div | Opcodes::Comp |
                               Opcodes::Inp | Opcodes::Out | Opcodes::Goto |
                               Opcodes::Dup)) => {
                    match opcode {
                        Opcodes::Exit => {
                            if stack.is_empty() {
                                return stack.pop().unwrap_or_default();
                            }
                            return stack.pop().unwrap();
                        },
                        Opcodes::Push => {
                            pc += 1;
                            stack.push(codes[pc] as i32);
                            pc += 1;
                        },
                        Opcodes::Add => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            stack.push(a + b);
                            pc += 1;
                        },
                        Opcodes::Sub => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            stack.push(a - b);
                            pc += 1;
                        },
                        Opcodes::Mult => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            stack.push(a * b);
                            pc += 1;
                        },
                        Opcodes::Div => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            if b == 0 || (a == i32::MIN && b == -1) {
                                throw::math_err("division by zero");
                            }
                            stack.push(a / b);
                            pc += 1;
                        },
                        Opcodes::Comp => {
                            let b = stack.pop().unwrap();
                            let a = stack.pop().unwrap();
                            pc += 1;
                            let comp_code = codes[pc];
                            let result = match comp_code {
                                CompCodes::Eq as u8 => a == b,
                                CompCodes::Neq as u8 => a != b,
                                CompCodes::Lt as u8 => a < b,
                                CompCodes::Le as u8 => a <= b,
                                CompCodes::Gt as u8 => a > b,
                                CompCodes::Ge as u8 => a >= b,
                                _ => {
                                    throw::op_err("comparison", comp_code);
                                    false
                                },
                            };
                            stack.push(result as i32);
                            pc += 1;
                        },
                        Opcodes::Inp => {
                            pc += 1;
                            match codes[pc] {
                                TypeCode::Int as u8 => {
                                    print!(">");
                                    io::stdout().flush().unwrap();
                                    let input = io::stdin().read_line().unwrap();
                                    let x = input.trim().parse::<i32>().unwrap();
                                    stack.push(x);
                                },
                                TypeCode::Chr as u8 => {
                                    print!(">");
                                    io::stdout().flush().unwrap();
                                    let input = io::stdin().bytes().next().unwrap().unwrap();
                                    stack.push(input as i32);
                                },
                                _ => throw::op_err("input type", codes[pc]),
                            }
                            pc += 1;
                        },
                        Opcodes::Out => {
                            pc += 1;
                            match codes[pc] {
                                TypeCode::Int as u8 => {
                                    print!("{}", stack.pop().unwrap());
                                },
                                TypeCode::Chr as u8 => {
                                    print!("{}", stack.pop().unwrap() as u8 as char);
                                },
                                _ => throw::op_err("output type", codes[pc]),
                            }
                            pc += 1;
                        },
                        Opcodes::Goto => {
                            pc += 1;
                            if stack.pop().unwrap() == 1 {
                                pc = codes[pc] as usize;
                            } else {
                                pc += 1;
                            }
                        },
                        Opcodes::Dup => {
                            let x = stack.pop().unwrap();
                            stack.push(x);
                            stack.push(x);
                            pc += 1;
                        },
                        _ => unreachable!(),
                    }
                },
                _ => {
                    throw::op_err("operation", codes[pc]);
                    run = false;
                },
            }
        }
    }
    0
}
