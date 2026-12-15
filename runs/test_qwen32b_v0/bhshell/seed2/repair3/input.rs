use crate::dynamicarr::{get_args, get_string, ArgList, Str};
use std::io::{self, Read};

/// Represents a command, including its arguments, pipe-arguments,
/// and redirection information, in a safe Rust form.
#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Option<Vec<String>>,
    pub redirect_file_name: Option<String>,
}

/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
pub fn bhshell_read_line() -> String {
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line");
    s.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut s = Str::default();
    let mut redirect: Option<String> = None;
    let mut current = 0; // 0 = ARG, 1 = PIPE_ARG, 2 = REDIRECT

    for c in line.chars() {
        if c == ' ' || c == '\t' || c == '\n' {
            if s.position > 0 {
                let string = get_string(&s);
                s.items.clear();
                s.position = 0;
                s.bufsize = 0;

                match current {
                    0 => {
                        args.items.push(string);
                    }
                    1 => {
                        pipe_args.items.push(string);
                    }
                    2 => {
                        redirect = Some(string);
                    }
                    _ => {}
                }
            }
        } else if c == '|' {
            if s.position > 0 {
                let string = get_string(&s);
                s.items.clear();
                s.position = 0;
                s.bufsize = 0;

                args.items.push(string);
                args.items.push("".to_string());
            }
            current = 1;
        } else if c == '>' {
            if s.position > 0 {
                let string = get_string(&s);
                s.items.clear();
                s.position = 0;
                s.bufsize = 0;

                match current {
                    0 => {
                        args.items.push(string);
                        args.items.push("".to_string());
                    }
                    1 => {
                        pipe_args.items.push(string);
                        pipe_args.items.push("".to_string());
                    }
                    _ => {}
                }
            }
            current = 2;
        } else {
            s.items.push(c);
            s.position += 1;
        }
    }

    if s.position > 0 {
        let string = get_string(&s);
        s.items.clear();
        s.position = 0;
        s.bufsize = 0;

        match current {
            0 => {
                args.items.push(string);
            }
            1 => {
                pipe_args.items.push(string);
            }
            2 => {
                redirect = Some(string);
            }
            _ => {}
        }
    }

    if args.position == 0 {
        return Command::default();
    }

    let args_vec = get_args(&args);
    let pipe_args_vec = if pipe_args.position > 0 { Some(get_args(&pipe_args)) } else { None };

    Command {
        args: args_vec,
        pipe_args: pipe_args_vec,
        redirect_file_name: redirect,
    }
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // No need to do anything as Rust handles memory management.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
