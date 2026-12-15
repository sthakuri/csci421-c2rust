use crate::dynamicarr::{get_args, get_string, ArgList, Str};
use std::io::{self, Write};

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
    print!("$ ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    input.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut redirect = Str::default();
    let mut current = "ARG";
    let mut s = Str::default();

    for c in line.chars() {
        if c == ' ' {
            if s.position > 0 {
                if current == "ARG" {
                    da_append(&mut args, get_string(&s));
                } else if current == "PIPE_ARG" {
                    da_append(&mut pipe_args, get_string(&s));
                } else {
                    da_append(&mut redirect, get_string(&s));
                }
                s = Str::default();
            }
        } else if c == '|' {
            if s.position > 0 {
                da_append(&mut args, get_string(&s));
                s = Str::default();
            }
            current = "PIPE_ARG";
        } else if c == '>' {
            if s.position > 0 {
                if current == "ARG" {
                    da_append(&mut args, get_string(&s));
                } else if current == "PIPE_ARG" {
                    da_append(&mut pipe_args, get_string(&s));
                }
                s = Str::default();
            }
            current = "REDIRECT";
        } else {
            da_append(&mut s, c);
        }
    }

    if s.position > 0 {
        if current == "ARG" {
            da_append(&mut args, get_string(&s));
        } else if current == "PIPE_ARG" {
            da_append(&mut pipe_args, get_string(&s));
        } else {
            da_append(&mut redirect, get_string(&s));
        }
    }

    cmd.args = get_args(&args);
    cmd.pipe_args = if pipe_args.position > 0 { Some(get_args(&pipe_args)) } else { None };
    cmd.redirect_file_name = if redirect.position > 0 { Some(get_string(&redirect)) } else { None };

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // In Rust, the memory is automatically managed, so no need to explicitly free it.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}

/// Appends a character to a Str.
fn da_append(s: &mut Str, c: char) {
    if s.position >= s.bufsize {
        if s.bufsize == 0 {
            s.bufsize = super::dynamicarr::DA_BUFFER_SIZE;
        } else {
            s.bufsize *= 2;
        }
        s.items.reserve_exact(s.bufsize - s.items.len());
    }
    s.items.push(c);
    s.position += 1;
}
