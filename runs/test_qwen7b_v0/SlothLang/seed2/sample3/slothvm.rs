mod parser;
mod stack;
mod throw;

pub type UByte = u8;

#[derive(Debug, PartialEq)]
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

#[derive(Debug, PartialEq)]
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
    let mut program = sbin.take().expect("No program to execute");
    let mut stack = stack::Stack::new();
    let mut pc = 0;

    loop {
        if pc >= program.codes.len() {
            break;
        }
        match Opcodes::from_u8(program.codes[pc]) {
            Some(Opcodes::Exit) => {
                if stack.is_empty() {
                    break;
                }
                return stack.pop().unwrap();
            }
            Some(Opcodes::Add) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
                pc += 1;
            }
            Some(Opcodes::Sub) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
                pc += 1;
            }
            Some(Opcodes::Mult) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
                pc += 1;
            }
            Some(Opcodes::Div) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                if b == 0 {
                    throw::math_err("division by zero");
                }
                stack.push(a / b);
                pc += 1;
            }
            Some(Opcodes::Comp) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                let op = Opcodes::from_u8(program.codes[pc + 1]).unwrap();
                pc += 2;
                let res = match op {
                    Opcodes::Eq => a == b,
                    Opcodes::Neq => a != b,
                    Opcodes::Lt => a < b,
                    Opcodes::Le => a <= b,
                    Opcodes::Gt => a > b,
                    Opcodes::Ge => a >= b,
                    _ => panic!("Invalid comparison opcode"),
                };
                stack.push(res as i32);
            }
            Some(Opcodes::Inp) => {
                pc += 1;
                let input_type = Opcodes::from_u8(program.codes[pc]).unwrap();
                pc += 1;
                let value = match input_type {
                    Opcodes::Int => {
                        println!(">");
                        io::stdin().read_line().unwrap().trim().parse::<i32>().unwrap()
                    }
                    Opcodes::Chr => {
                        println!(">");
                        io::stdin().read_line().unwrap().trim().chars().next().unwrap() as i32
                    }
                    _ => panic!("Invalid input type"),
                };
                stack.push(value);
            }
            Some(Opcodes::Out) => {
                pc += 1;
                let output_type = Opcodes::from_u8(program.codes[pc]).unwrap();
                pc += 1;
                match output_type {
                    Opcodes::Int => {
                        let x = stack.pop().unwrap();
                        print!("{}", x);
                    }
                    Opcodes::Chr => {
                        let x = stack.pop().unwrap() as u8;
                        print!("{}", x as char);
                    }
                    _ => panic!("Invalid output type"),
                }
            }
            Some(Opcodes::Goto) => {
                let cond = stack.pop().unwrap();
                pc += if cond == 1 { 1 } else { 2 };
            }
            Some(Opcodes::Push) => {
                pc += 1;
                stack.push(program.codes[pc] as i32);
                pc += 1;
            }
            Some(Opcodes::Dup) => {
                let x = stack.pop().unwrap();
                stack.push(x);
                stack.push(x);
                pc += 1;
            }
            None => panic!("Invalid opcode"),
        }
    }

    0
}
