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
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = vec![];
    let mut pipe_args = vec![];
    let mut redirect = None;
    let mut current_arg = String::new();
    let mut current_state = "ARG";

    for ch in line.chars() {
        if ch == ' ' || ch == '\t' {
            if !current_arg.is_empty() {
                match current_state {
                    "ARG" => args.push(current_arg.clone()),
                    "PIPE_ARG" => pipe_args.push(current_arg.clone()),
                    "REDIRECT" => redirect = Some(current_arg.clone()),
                    _ => {}
                }
                current_arg.clear();
            }
        } else if ch == '|' {
            if !current_arg.is_empty() {
                args.push(current_arg.clone());
                current_arg.clear();
            }
            current_state = "PIPE_ARG";
        } else if ch == '>' {
            if !current_arg.is_empty() {
                match current_state {
                    "ARG" => args.push(current_arg.clone()),
                    "PIPE_ARG" => pipe_args.push(current_arg.clone()),
                    _ => {}
                }
                current_arg.clear();
            }
            current_state = "REDIRECT";
        } else {
            current_arg.push(ch);
        }
    }

    if !current_arg.is_empty() {
        match current_state {
            "ARG" => args.push(current_arg),
            "PIPE_ARG" => pipe_args.push(current_arg),
            "REDIRECT" => redirect = Some(current_arg),
            _ => {}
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
    // No need to do anything as Rust handles memory management.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
