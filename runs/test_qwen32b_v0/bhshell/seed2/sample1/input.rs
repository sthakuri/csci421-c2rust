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
    let mut cmd = Command::default();
    let mut args = Vec::new();
    let mut pipe_args = Vec::new();
    let mut redirect_file = None;
    let mut current = String::new();
    let mut in_pipe = false;

    for ch in line.chars() {
        match ch {
            ' ' | '\t' => {
                if !current.is_empty() {
                    if in_pipe {
                        pipe_args.push(current.clone());
                    } else {
                        args.push(current.clone());
                    }
                    current.clear();
                }
            }
            '|' => {
                if !current.is_empty() {
                    args.push(current.clone());
                    current.clear();
                }
                in_pipe = true;
            }
            '>' => {
                if !current.is_empty() {
                    if in_pipe {
                        pipe_args.push(current.clone());
                    } else {
                        args.push(current.clone());
                    }
                    current.clear();
                }
                redirect_file = Some(String::new());
            }
            _ => {
                current.push(ch);
            }
        }
    }

    if !current.is_empty() {
        if in_pipe {
            pipe_args.push(current);
        } else if let Some(ref mut redirect) = redirect_file {
            *redirect = current;
        } else {
            args.push(current);
        }
    }

    cmd.args = args;
    if !pipe_args.is_empty() {
        cmd.pipe_args = Some(pipe_args);
    }
    cmd.redirect_file_name = redirect_file;

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // In Rust, memory is managed automatically, so there's nothing to do here.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
