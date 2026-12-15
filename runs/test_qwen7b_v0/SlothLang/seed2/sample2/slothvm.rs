use crate::throw;
use crate::stack::Stack;
use crate::slothvm::{UByte, Opcodes, CompCodes, TypeCode, SlothProgram};

pub fn execute(sbin: &mut Option<SlothProgram>) -> i32 {
    let mut stack = Stack::new();
    let mut pc = 0;

    if let Some(ref mut sbin) = *sbin {
        let P = &sbin.codes;

        let mut run = true;
        while run {
            match P[pc] {
                Opcodes::EXIT as u8 => {
                    if stack.is_empty() {
                        return 0;
                    } else {
                        return stack.pop().unwrap();
                    }
                },
                Opcodes::ADD as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a + b);
                    pc += 1;
                },
                Opcodes::SUB as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a - b);
                    pc += 1;
                },
                Opcodes::MULT as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    stack.push(a * b);
                    pc += 1;
                },
                Opcodes::DIV as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    if b == 0 {
                        throw::math_err("division by zero");
                    } else if a == i32::MIN && b == -1 {
                        throw::math_err("division by zero");
                    } else {
                        stack.push(a / b);
                    }
                    pc += 1;
                },
                Opcodes::COMP as u8 => {
                    let b = stack.pop().unwrap();
                    let a = stack.pop().unwrap();
                    pc += 1;
                    match P[pc] {
                        CompCodes::EQ as u8 => stack.push((a == b) as i32),
                        CompCodes::NEQ as u8 => stack.push((a != b) as i32),
                        CompCodes::LT as u8 => stack.push((a < b) as i32),
                        CompCodes::LE as u8 => stack.push((a <= b) as i32),
                        CompCodes::GT as u8 => stack.push((a > b) as i32),
                        CompCodes::GE as u8 => stack.push((a >= b) as i32),
                        _ => throw::op_err("comparison", P[pc]),
                    };
                    pc += 1;
                },
                Opcodes::INP as u8 => {
                    pc += 1;
                    match P[pc] {
                        TypeCode::INT as u8 => {
                            print!("> ");
                            io::stdout().flush().unwrap();
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).unwrap();
                            let x: i32 = input.trim().parse().unwrap();
                            stack.push(x);
                        },
                        TypeCode::CHR as u8 => {
                            print!("> ");
                            io::stdout().flush().unwrap();
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).unwrap();
                            let x = input.trim().chars().next().unwrap() as i32;
                            stack.push(x);
                        },
                        _ => throw::op_err("input type", P[pc]),
                    }
                    pc += 1;
                },
                Opcodes::OUT as u8 => {
                    pc += 1;
                    match P[pc] {
                        TypeCode::INT as u8 => {
                            print!("{}", stack.pop().unwrap());
                        },
                        TypeCode::CHR as u8 => {
                            print!("{}", stack.pop().unwrap() as u8 as char);
                        },
                        _ => throw::op_err("output type", P[pc]),
                    }
                    pc += 1;
                },
                Opcodes::GOTO as u8 => {
                    pc += 1;
                    if stack.pop().unwrap() == 1 {
                        pc = P[pc] as usize;
                    } else {
                        pc += 1;
                    }
                },
                Opcodes::PUSH as u8 => {
                    pc += 1;
                    stack.push(P[pc] as i32);
                    pc += 1;
                },
                Opcodes::DUP as u8 => {
                    if let Some(top) = stack.peek(0) {
                        stack.push(*top);
                    }
                    pc += 1;
                },
                _ => throw::op_err("operation", P[pc]),
            }
        }
    }

    0
}
