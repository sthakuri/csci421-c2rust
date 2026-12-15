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
    use std::io::{self, Write};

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
    let mut args = Vec::new();
    let mut pipe_args = Vec::new();
    let mut redirect = None;
    let mut current = "ARG";
    let mut s = String::new();

    for c in line.chars() {
        if c == ' ' {
            if !s.is_empty() {
                if current == "ARG" {
                    args.push(s.clone());
                } else if current == "PIPE_ARG" {
                    pipe_args.push(s.clone());
                } else {
                    redirect = Some(s.clone());
                }
                s.clear();
            }
        } else if c == '|' {
            if !s.is_empty() {
                args.push(s.clone());
                s.clear();
            }
            current = "PIPE_ARG";
        } else if c == '>' {
            if !s.is_empty() {
                if current == "ARG" {
                    args.push(s.clone());
                } else if current == "PIPE_ARG" {
                    pipe_args.push(s.clone());
                }
                s.clear();
            }
            current = "REDIRECT";
        } else {
            s.push(c);
        }
    }

    if !s.is_empty() {
        if current == "ARG" {
            args.push(s.clone());
        } else if current == "PIPE_ARG" {
            pipe_args.push(s.clone());
        } else {
            redirect = Some(s.clone());
        }
    }

    cmd.args = args;
    cmd.pipe_args = pipe_args;
    cmd.redirect_file_name = redirect;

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
