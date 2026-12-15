use std::collections::VecDeque;
use crate::{parser, throw};
use crate::slothvm::{UByte, Opcodes, CompCodes, TypeCode, SlothProgram};
use crate::stack::Stack;

pub fn execute(sbin: &mut Option<SlothProgram>) -> Result<i32, &'static str> {
    let mut program = sbin.take().ok_or("No program to execute")?;
    let mut stack = Stack::new();
    let mut pc = 0;

    while pc < program.codes.len() {
        match program.codes[pc] {
            Opcodes::EXIT => {
                if stack.is_empty() {
                    return Ok(0);
                }
                let result = stack.pop().unwrap_or_default();
                return Ok(result);
            }
            Opcodes::ADD => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a + b);
                pc += 1;
            }
            Opcodes::SUB => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a - b);
                pc += 1;
            }
            Opcodes::MULT => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                stack.push(a * b);
                pc += 1;
            }
            Opcodes::DIV => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                if b == 0 {
                    return Err("Division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            Opcodes::COMP => {
                let b = stack.pop().unwrap_or_default();
                let a = stack.pop().unwrap_or_default();
                pc += 1;
                match program.codes[pc] {
                    CompCodes::EQ => stack.push((a == b) as i32),
                    CompCodes::NEQ => stack.push((a != b) as i32),
                    CompCodes::LT => stack.push((a < b) as i32),
                    CompCodes::LE => stack.push((a <= b) as i32),
                    CompCodes::GT => stack.push((a > b) as i32),
                    CompCodes::GE => stack.push((a >= b) as i32),
                    _ => return Err("Invalid comparison operation"),
                }
                pc += 1;
            }
            Opcodes::INP => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::INT => {
                        print!(">");
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap_or_default();
                        if let Ok(num) = input.trim().parse::<i32>() {
                            stack.push(num);
                        } else {
                            return Err("Invalid integer input");
                        }
                    }
                    TypeCode::CHR => {
                        print!(">");
                        let mut input = String::new();
                        std::io::stdin().read_line(&mut input).unwrap_or_default();
                        if let Some(chr) = input.trim().chars().next() {
                            stack.push(chr as i32);
                        } else {
                            return Err("Invalid character input");
                        }
                    }
                    _ => return Err("Invalid input type"),
                }
                pc += 1;
            }
            Opcodes::OUT => {
                pc += 1;
                match program.codes[pc] {
                    TypeCode::INT => {
                        if let Some(val) = stack.pop() {
                            print!("{}", val);
                        }
                    }
                    TypeCode::CHR => {
                        if let Some(val) = stack.pop() {
                            print!("{}", val as u8 as char);
                        }
                    }
                    _ => return Err("Invalid output type"),
                }
                pc += 1;
            }
            Opcodes::GOTO => {
                if stack.pop() == Some(1) {
                    pc = program.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            Opcodes::PUSH => {
                pc += 1;
                stack.push(program.codes[pc] as i32);
                pc += 1;
            }
            Opcodes::DUP => {
                if let Some(val) = stack.pop() {
                    stack.push(val);
                    stack.push(val);
                }
                pc += 1;
            }
            _ => return Err("Invalid operation"),
        }
    }

    Ok(0)
}
