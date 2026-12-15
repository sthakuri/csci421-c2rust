use crate::dynamicarr::{get_args, ArgList, Str};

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
    std::io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut s = Str::default();
    let mut redirect: Option<String> = None;
    let mut current = "ARG";

    for c in line.chars() {
        if c.is_whitespace() {
            if s.position > 0 {
                let string = get_string(&s);
                match current {
                    "ARG" => args.items.push(string),
                    "PIPE_ARG" => pipe_args.items.push(string),
                    _ => redirect = Some(string),
                }
                s.items.clear();
                s.position = 0;
            }
        } else if c == '|' {
            if s.position > 0 {
                let string = get_string(&s);
                match current {
                    "ARG" => args.items.push(string),
                    _ => return Command::default(),
                }
                args.items.push(String::new());
                s.items.clear();
                s.position = 0;
            }
            current = "PIPE_ARG";
        } else if c == '>' {
            if s.position > 0 {
                let string = get_string(&s);
                match current {
                    "ARG" => args.items.push(string),
                    "PIPE_ARG" => pipe_args.items.push(string),
                    _ => return Command::default(),
                }
                s.items.clear();
                s.position = 0;
            }
            current = "REDIRECT";
        } else {
            s.items.push(c);
            s.position += 1;
        }
    }

    if s.position > 0 {
        let string = get_string(&s);
        match current {
            "ARG" => args.items.push(string),
            "PIPE_ARG" => pipe_args.items.push(string),
            _ => redirect = Some(string),
        }
    }

    if args.items.is_empty() {
        return Command::default();
    }

    let mut cmd = Command::default();
    cmd.args = args.items;
    if !pipe_args.items.is_empty() {
        cmd.pipe_args = pipe_args.items;
    }
    cmd.redirect_file_name = redirect;

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // In Rust, dropping the command will free its contents.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
