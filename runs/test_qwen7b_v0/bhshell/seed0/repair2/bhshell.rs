use crate::input::Command;
pub const BUF_SIZE: usize = 64;
static BH_SHELL_BUILTIN_STR: [&str; 3] = ["cd", "help", "exit"];
use std::io::{self, Write};
use std::path::PathBuf;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut args: Vec<&str> = Vec::new();
    let mut status = 1;

    loop {
        let dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")).display();
        print!("{}$ ", dir);
        io::stdout().flush().unwrap();

        let line = bhshell_read_line();
        let cmd = bhshell_parse(&line);

        if cmd.is_none() {
            println!("Invalid Command");
            continue;
        }

        status = bhshell_execute(&mut cmd.unwrap());

        // Freeing resources
        drop(dir);
        drop(line);
        destroy_command(&cmd.unwrap());
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    if let Some(index) = BH_SHELL_BUILTIN_STR.iter().position(|&builtin| builtin == cmd.args[0]) {
        match index {
            0 => bhshell_cd(&cmd.args),
            1 => bhshell_help(&cmd.args),
            2 => bhshell_exit(&cmd.args),
            _ => unreachable!(),
        }
    } else {
        bhshell_launch(cmd)
    }
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut pid: Option<std::process::Child> = None;
    let mut status = 1;

    if let Some(ref redirect_file_name) = cmd.redirect_file_name {
        let (mut reader, writer) = std::os::unix::net::UnixStream::pair().unwrap();
        pid = Some(std::process::Command::new(&cmd.args[0])
            .args(&cmd.args[1..])
            .stdout(writer.try_clone().unwrap())
            .spawn()
            .expect("Failed to spawn child process"));

        write_to_redirect(&mut reader, &cmd).unwrap();
    } else if let Some(ref pipe_args) = cmd.pipe_args {
        let (mut reader, writer) = std::os::unix::net::UnixStream::pair().unwrap();
        pid = Some(std::process::Command::new(&cmd.args[0])
            .args(&cmd.args[1..])
            .stdout(writer.try_clone().unwrap())
            .spawn()
            .expect("Failed to spawn child process"));

        let pipe_pid = Some(std::process::Command::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(reader.try_clone().unwrap())
            .stdout(writer.try_clone().unwrap())
            .spawn()
            .expect("Failed to spawn child process"));

        wait_for_processes(&mut pid.take().unwrap(), &mut pipe_pid.take().unwrap()).unwrap();
    } else {
        pid = Some(std::process::Command::new(&cmd.args[0])
            .args(&cmd.args[1..])
            .spawn()
            .expect("Failed to spawn child process"));
    }

    if let Some(mut p) = pid {
        p.wait().unwrap();
        status = p.status.code().unwrap_or(-1);
    }

    status
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(_args: &[String]) -> i32 {
    if _args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }

    if let Err(_) = std::env::set_current_dir(&_args[1]) {
        eprintln!("bhshell");
        return 1;
    }

    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");

    for (i, &builtin) in BH_SHELL_BUILTIN_STR.iter().enumerate() {
        println!("\t {} {}", i + 1, builtin);
    }

    1
}

/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_exit(_args: &[String]) -> i32 {
    0
}

/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> usize {
    BH_SHELL_BUILTIN_STR.len()
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(reader: &mut std::os::unix::net::UnixStream, cmd: &Command) -> Result<(), io::Error> {
    let mut buffer = [0u8; 1024];
    while let Ok(bytes_read) = reader.read(&mut buffer) {
        if bytes_read == 0 {
            break;
        }
        std::fs::write(&cmd.redirect_file_name.as_ref().unwrap(), &buffer[..bytes_read])?;
    }
    Ok(())
}

fn wait_for_processes(child: &mut std::process::Child, pipe_child: &mut std::process::Child) -> io::Result<()> {
    let mut status = std::process::ExitStatus::from_raw(0);
    loop {
        if let Some(exit_status) = child.try_wait()? {
            status = exit_status;
            break;
        }
        if let Some(exit_status) = pipe_child.try_wait()? {
            status = exit_status;
            break;
        }
    }
    Ok(())
}
