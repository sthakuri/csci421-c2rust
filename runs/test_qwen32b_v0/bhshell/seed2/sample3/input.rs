use crate::dynamicarr::{ArgList, Str};

#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}

pub fn bhshell_read_line() -> String {
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end_matches('\n').to_string()
}

pub fn bhshell_parse(line: &str) -> Command {
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut s = Str::default();
    let mut redirect = None;
    let mut current = ARG;

    for c in line.chars() {
        if c == ' ' || c == '\t' {
            if s.position > 0 {
                let string = get_string(&s);
                match current {
                    ARG => da_append(&mut args, string),
                    PIPE_ARG => da_append(&mut pipe_args, string),
                    REDIRECT => redirect = Some(string),
                }
                s.position = 0;
            }
        } else if c == '|' {
            if s.position > 0 {
                let string = get_string(&s);
                match current {
                    ARG => {
                        da_append(&mut args, string);
                        da_append(&mut args, "".to_string());
                    },
                    _ => return Command::default(),
                }
                s.position = 0;
            }
            current = PIPE_ARG;
        } else if c == '>' {
            if s.position > 0 {
                let string = get_string(&s);
                match current {
                    ARG => {
                        da_append(&mut args, string);
                        da_append(&mut args, "".to_string());
                    },
                    PIPE_ARG => {
                        da_append(&mut pipe_args, string);
                        da_append(&mut pipe_args, "".to_string());
                    },
                    _ => (),
                }
                s.position = 0;
            }
            current = REDIRECT;
        } else {
            s.items.push(c);
            s.position += 1;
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
        pipe_args: get_args(&pipe_args),
        redirect_file_name: redirect,
    }
}

pub fn destroy_command(_cmd: Command) {
    // No need to do anything as Rust will automatically handle memory management.
}

pub fn new_command() -> Command {
    Command::default()
}

fn da_append<T>(list: &mut ArgList, item: T) where T: Into<String> {
    list.items.push(item.into());
    list.position += 1;
}

fn get_string(s: &Str) -> String {
    s.items.clone()
}

const ARG: u8 = 0;
const PIPE_ARG: u8 = 1;
const REDIRECT: u8 = 2;
