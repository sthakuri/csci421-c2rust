use crate::dynamicarr::{ArgList, get_args, get_string, destroy_args};
use std::ffi::OsStr;
use std::io::{self, Read};

#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}

pub fn bhshell_read_line() -> Option<String> {
    let mut buffer = String::with_capacity(BUF_SIZE);
    io::stdin().read_line(&mut buffer)?;
    Some(buffer.trim().to_string())
}

pub fn bhshell_parse(line: &str) -> Option<Command> {
    let mut args: Vec<String> = Vec::new();
    let mut pipe_args: Vec<String> = Vec::new();
    let mut redirect = None;
    let mut state = State::Argument;

    for token in line.split_whitespace() {
        match state {
            State::Argument => {
                if token == "|" {
                    args.push(token.to_string());
                    state = State::PipeArgument;
                } else if token == ">" {
                    args.push(token.to_string());
                    state = State::Redirect;
                } else {
                    args.push(token.to_string());
                }
            }
            State::PipeArgument => {
                if token == ">" {
                    pipe_args.push(token.to_string());
                    state = State::Redirect;
                } else {
                    pipe_args.push(token.to_string());
                    state = State::PipeArgument;
                }
            }
            State::Redirect => {
                redirect = Some(token.to_string());
                state = State::Argument;
            }
        }
    }

    if !args.is_empty() {
        Some(Command {
            args,
            pipe_args,
            redirect_file_name: redirect,
        })
    } else {
        None
    }
}

pub fn destroy_command(cmd: Command) {
    destroy_args(cmd.args);
    destroy_args(cmd.pipe_args);
    drop(cmd.redirect_file_name);
}

pub fn new_command() -> Command {
    Command::default()
}

enum State {
    Argument,
    PipeArgument,
    Redirect,
}
