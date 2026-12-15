use std::env;
use std::process::{Command, Stdio};
use crate::input::Command;
pub const BUF_SIZE: usize = 64;

fn change_directory(args: &[String]) -> i32 {
    if let Some(path) = args.get(1) {
        if env::set_current_dir(path).is_err() {
            eprintln!("bhshell: could not change directory to {}", path);
            return 1;
        }
    } else {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }
    1
}

fn print_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    for (i, &builtin) in bhshell_builtin_str.iter().enumerate() {
        println!("\t {}.\t{}", i + 1, builtin);
    }
    1
}

fn exit_shell(_args: &[String]) -> i32 {
    0
}

fn execute_command(cmd: &mut Command) -> i32 {
    match cmd.status() {
        Ok(status) => status.code().unwrap_or(-1),
        Err(_) => -1,
    }
}

fn launch_command(cmd: &mut Command) -> i32 {
    let mut command = Command::new(&cmd.args[0])
        .stdout(if cmd.redirect_file_name.is_some() {
            Stdio::piped()
        } else {
            Stdio::inherit()
        })
        .stderr(Stdio::inherit());

    for arg in &cmd.args[1..] {
        command.arg(arg);
    }

    if let Some(ref redirect_file_name) = cmd.redirect_file_name {
        let output = command.output().expect("Failed to execute command");
        let mut file = std::fs::File::create(redirect_file_name)
            .expect("Could not open file for writing");
        file.write_all(&output.stdout)
            .expect("Could not write to file");
    } else {
        command.spawn().expect("Failed to start command");
    }

    1
}

pub fn bhshell_loop() {
    loop {
        print!("[{}] $ ", env::current_dir().unwrap().display());
        io::stdout().flush().unwrap();

        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer).unwrap();

        if buffer.trim().is_empty() {
            continue;
        }

        let mut cmd = bhshell_parse(buffer.as_str());
        if cmd.args.is_empty() {
            eprintln!("Invalid Command");
            continue;
        }

        let status = match cmd.args[0].as_str() {
            "cd" => change_directory(&cmd.args),
            "help" => print_help(&cmd.args),
            "exit" => exit_shell(&cmd.args),
            _ => launch_command(&mut cmd),
        };

        destroy_command(cmd);
        if status == 0 {
            break;
        }
    }
}

pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    execute_command(cmd)
}

pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    launch_command(cmd)
}

pub fn bhshell_cd(args: &[String]) -> i32 {
    change_directory(args)
}

pub fn bhshell_help(args: &[String]) -> i32 {
    print_help(args)
}

pub fn bhshell_exit(args: &[String]) -> i32 {
    exit_shell(args)
}

pub fn bhshell_num_builtins() -> i32 {
    bhshell_builtin_str.len() as i32
}

pub fn write_to_redirect(redirect_fd: &mut [i32; 2], cmd: &mut Command) {
    unimplemented!()
}

pub const BH_SHELL_BUILTIN_STR: [&str; 3] = ["cd", "help", "exit"];
pub static BH_SHELL_BUILTIN_FUNC: &[fn(&[String]) -> i32] = [
    bhshell_cd,
    bhshell_help,
    bhshell_exit,
];
