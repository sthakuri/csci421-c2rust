use crate::dynamicarr;
use std::ffi::OsStr;
use std::path::PathBuf;
/// Represents a command, including its arguments, pipe-arguments,
/// and redirection information, in a safe Rust form.
#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}
/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
pub fn bhshell_read_line() -> String {
    let mut buffer = String::new();
    std::io::stdin().read_line(&mut buffer).expect("Failed to read line");
    buffer.trim_end().to_string()
}
/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = Vec::new();
    let mut pipe_args = Vec::new();
    let mut redirect_file_name = None;

    let parts: Vec<&str> = line.split_whitespace().collect();
    let mut iter = parts.into_iter();
    let mut current = ArgType::Arg;

    while let Some(part) = iter.next() {
        if part == "|" {
            if current == ArgType::Redirect {
                eprintln!("Invalid syntax near |");
                return Command::default();
            }
            current = ArgType::PipeArg;
        } else if part == ">" {
            if current == ArgType::PipeArg {
                eprintln!("Invalid syntax near >");
                return Command::default();
            }
            current = ArgType::Redirect;
        } else {
            if current == ArgType::Redirect {
                redirect_file_name = Some(part.to_string());
                current = ArgType::Arg;
            } else if current == ArgType::PipeArg {
                pipe_args.push(part.to_string());
            } else {
                args.push(part.to_string());
            }
        }
    }

    if current == ArgType::Redirect {
        eprintln!("Missing filename for >");
        return Command::default();
    }

    Command {
        args,
        pipe_args,
        redirect_file_name,
    }
}
/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(cmd: Command) {
    drop(cmd);
}
/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}

enum ArgType {
    Arg,
    PipeArg,
    Redirect,
}
