use crate::dynamicarr::{get_args, ArgList, Str};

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
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut s = Str::default();
    let mut redirect = None;
    let mut current = ARG;

    for c in line.chars() {
        match current {
            ARG => {
                if c.is_whitespace() {
                    if s.position > 0 {
                        let string = get_string(&s);
                        s.position = 0;
                        s.items.clear();
                        da_append(&mut args, string);
                    }
                } else if c == '|' {
                    if s.position > 0 {
                        let string = get_string(&s);
                        s.position = 0;
                        s.items.clear();
                        da_append(&mut args, string);
                        da_append(&mut args, String::new()); // Null terminator equivalent
                    }
                    current = PIPE_ARG;
                } else if c == '>' {
                    if s.position > 0 {
                        let string = get_string(&s);
                        s.position = 0;
                        s.items.clear();
                        da_append(&mut args, string);
                        da_append(&mut args, String::new()); // Null terminator equivalent
                    }
                    current = REDIRECT;
                } else {
                    da_append(&mut s, c);
                }
            }
            PIPE_ARG => {
                if c.is_whitespace() {
                    if s.position > 0 {
                        let string = get_string(&s);
                        s.position = 0;
                        s.items.clear();
                        da_append(&mut pipe_args, string);
                    }
                } else if c == '>' {
                    return Command::default(); // Invalid syntax
                } else {
                    da_append(&mut s, c);
                }
            }
            REDIRECT => {
                if c.is_whitespace() {
                    continue;
                } else {
                    if s.position > 0 {
                        s.items.push(c);
                    } else {
                        da_append(&mut s, c);
                    }
                }
            }
        }
    }

    if s.position > 0 {
        let string = get_string(&s);
        match current {
            ARG => da_append(&mut args, string),
            PIPE_ARG => da_append(&mut pipe_args, string),
            REDIRECT => redirect = Some(string),
        }
    }

    Command {
        args: get_args(&args),
        pipe_args: if pipe_args.position > 0 { Some(get_args(&pipe_args)) } else { None },
        redirect_file_name: redirect,
    }
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // No need to do anything in Rust as vectors are automatically freed
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}

#[derive(Debug, PartialEq)]
enum ARG_TYPE {
    ARG,
    PIPE_ARG,
    REDIRECT,
}

use ARG_TYPE::*;

fn da_append<T>(list: &mut ArgList, item: T) where T: Into<String> {
    list.items.push(item.into());
    list.position += 1;
}

fn da_append_str(list: &mut Str, item: char) {
    list.items.push(item);
    list.position += 1;
}
