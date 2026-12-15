use std::io::{self, Write};
use crate::dynamicarr::ArgList;
use crate::BH_SHELL_BUILTIN_STR;

#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}

pub fn bhshell_read_line() -> String {
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).unwrap();
    buffer.trim_end().to_string()
}

pub fn bhshell_parse(line: &str) -> Command {
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut redirect = None;
    let mut current_type = 0; // 0: ARG, 1: PIPE_ARG, 2: REDIRECT

    for part in line.split_whitespace() {
        if part == "|" {
            if args.position > 0 {
                args.append(part.to_string());
                args.append(None);
            }
            if part.ends_with('>') {
                eprintln!("bhshell: invalid syntax near |>");
                return Command::default();
            }
            current_type = 1;
        } else if part == ">" {
            if args.position > 0 {
                args.append(part.to_string());
                args.append(None);
            }
            if part.starts_with('|') {
                eprintln!("bhshell: invalid syntax near |>");
                return Command::default();
            }
            current_type = 2;
        } else {
            args.append(part.to_string());
        }
    }
    if args.position == 0 {
        return Command::default();
    }
    if args.position > 0 {
        args.append(None);
    }
    if current_type == 1 {
        pipe_args = args;
        args = ArgList::default();
    } else if current_type == 2 {
        redirect = Some(get_string(&args.items));
        args = ArgList::default();
    }
    Command {
        args: get_args(&args),
        pipe_args: get_args(&pipe_args),
        redirect_file_name: redirect,
    }
}

pub fn destroy_command(cmd: Command) {
    drop(cmd);
}

pub fn new_command() -> Command {
    Command::default()
}
