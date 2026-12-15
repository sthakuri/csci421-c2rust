use crate::dynamicarr::{get_args, get_string, ArgList, Str};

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
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = new_command();
    let mut args = line.split_whitespace();
    let mut arg = args.next().unwrap_or_default().to_string();

    if arg.contains('|') || arg.contains('>') {
        let parts: Vec<&str> = line.split(|c| c == '|' || c == '>').collect();
        let mut current_args = &parts[0];
        if current_args.ends_with(' ') {
            current_args = &current_args[..current_args.len() - 1];
        }
        cmd.args = current_args.split_whitespace().map(|s| s.to_string()).collect();

        if parts.len() > 1 {
            if parts[1].starts_with(' ') {
                cmd.pipe_args = parts[1][1..].split_whitespace().map(|s| s.to_string()).collect();
            } else {
                cmd.pipe_args = parts[1].split_whitespace().map(|s| s.to_string()).collect();
            }
        }

        if parts.len() > 2 {
            cmd.redirect_file_name = Some(parts[2].trim().to_string());
        }
    } else {
        cmd.args = arg.split_whitespace().map(|s| s.to_string()).collect();
    }

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // No need to manually free memory in Rust
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
