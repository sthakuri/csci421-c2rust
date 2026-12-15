use crate::{parser, throw, stack};
use std::i32;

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
    if sbin.is_none() {
        return 0;
    }

    let mut program = sbin.take().unwrap();
    let mut stack = stack::Stack::new();
    let mut pc = program.pc;

    loop {
        match program.codes[pc] {
            0x00 => { // Exit
                if stack.is_empty() {
                    return 0;
                }
                return stack.pop().unwrap();
            }
            0x01 => { // Push
                pc += 1;
                stack.push(program.codes[pc] as i32);
                pc += 1;
            }
            0x02 => { // Add
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
                pc += 1;
            }
            0x03 => { // Sub
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
                pc += 1;
            }
            0x04 => { // Mult
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
                pc += 1;
            }
            0x05 => { // Div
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
            0x06 => { // Comp
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                pc += 1;

                let res = match program.codes[pc] {
                    0x01 => a == b,
                    0x02 => a != b,
                    0x03 => a < b,
                    0x04 => a <= b,
                    0x05 => a > b,
                    0x06 => a >= b,
                    _ => {
                        throw::op_err("comparison", program.codes[pc]);
                        false
                    }
                };

                stack.push(res as i32);
                pc += 1;
            }
            0x07 => { // Inp
                pc += 1;

                let value = match program.codes[pc] {
                    0x01 => {
                        let mut input = String::new();
                        print!(">");
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        input.trim().parse::<i32>().expect("Please enter a valid integer")
                    }
                    0x02 => {
                        let mut input = String::new();
                        print!(">");
                        std::io::stdin().read_line(&mut input).expect("Failed to read line");
                        input.chars().next().unwrap() as i32
                    }
                    _ => {
                        throw::op_err("input type", program.codes[pc]);
                        0
                    }
                };

                stack.push(value);
                pc += 1;
            }
            0x08 => { // Out
                pc += 1;

                match program.codes[pc] {
                    0x01 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    }
                    0x02 => {
                        let x = stack.pop().unwrap();
                        print!("{}", x as u8 as char);
                    }
                    _ => {
                        throw::op_err("output type", program.codes[pc]);
                    }
                }

                pc += 1;
            }
            0x09 => { // Goto
                pc += 1;
                if stack.pop().unwrap() == 1 {
                    pc = program.codes[pc] as usize;
                } else {
                    pc += 1;
                }
            }
            0x0A => { // Dup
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
