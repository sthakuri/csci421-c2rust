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
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = Vec::new();
    let mut pipe_args = Vec::new();
    let mut redirect = None;
    let mut current_arg = String::new();
    let mut current_type = "ARG";

    for ch in line.chars() {
        match ch {
            ' ' | '\t' => {
                if !current_arg.is_empty() {
                    match current_type {
                        "ARG" => args.push(current_arg.clone()),
                        "PIPE_ARG" => pipe_args.push(current_arg.clone()),
                        "REDIRECT" => redirect = Some(current_arg.clone()),
                        _ => {}
                    }
                    current_arg.clear();
                }
            }
            '|' => {
                if !current_arg.is_empty() {
                    if current_type == "ARG" {
                        args.push(current_arg.clone());
                        args.push(String::new());
                    } else {
                        return Command::default();
                    }
                    current_arg.clear();
                }
                current_type = "PIPE_ARG";
            }
            '>' => {
                if !current_arg.is_empty() {
                    if current_type == "ARG" {
                        args.push(current_arg.clone());
                        args.push(String::new());
                    } else if current_type == "PIPE_ARG" {
                        pipe_args.push(current_arg.clone());
                        pipe_args.push(String::new());
                    }
                    current_arg.clear();
                }
                current_type = "REDIRECT";
            }
            _ => current_arg.push(ch),
        }
    }

    if !current_arg.is_empty() {
        match current_type {
            "ARG" => args.push(current_arg),
            "PIPE_ARG" => pipe_args.push(current_arg),
            "REDIRECT" => redirect = Some(current_arg),
            _ => {}
        }
    }

    if !args.is_empty() {
        cmd.args = args;
        if !pipe_args.is_empty() {
            cmd.pipe_args = pipe_args;
        }
        cmd.redirect_file_name = redirect;
    }

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // In Rust, structures are automatically dropped, so no need to do anything here.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
