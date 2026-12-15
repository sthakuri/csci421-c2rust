use std::env;
use std::ffi::CString;
use std::io::{self, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;

use crate::input::Command;

const BH_SHELL_BUILTIN_STR: [&str; 3] = ["cd", "help", "exit"];
const BH_SHELL_BUILTIN_FUNC: [fn(&[String]) -> i32; 3] = [
    bhshell_cd,
    bhshell_help,
    bhshell_exit,
];

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut prev_dir = env::current_dir().expect("Failed to get current directory");
    loop {
        print!("[{}] $ ", prev_dir.display());
        io::stdout().flush().unwrap();
        match bhshell_read_line() {
            Some(line) => {
                let cmd = bhshell_parse(&line);
                if cmd.is_none() {
                    println!("Invalid Command");
                    continue;
                }
                let status = bhshell_execute(&mut cmd.unwrap());
                prev_dir = env::current_dir().expect("Failed to get current directory");
                if status == 0 {
                    break;
                }
            }
            None => break,
        }
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    for &(builtin_str, builtin_func) in BH_SHELL_BUILTIN_STR.iter().zip(BH_SHELL_BUILTIN_FUNC.iter()) {
        if cmd.args[0] == builtin_str {
            return builtin_func(&cmd.args);
        }
    }
    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut command = CString::new(cmd.args.join(" ")).expect("Failed to create CString");

    let mut redirect_fd: [std::os::fd::RawFd; 2] = [-1, -1];
    if let Some(file_name) = cmd.redirect_file_name.as_ref() {
        let fd = open(file_name, libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC, 0o644);
        if fd == -1 {
            eprintln!("bhshell: Could not open file for writing");
            return 1;
        }
        redirect_fd[1] = fd;
    }

    let mut pipe_fd: [std::os::fd::RawFd; 2] = [-1, -1];
    if let Some(_) = cmd.pipe_args.as_ref() {
        if unsafe { libc::pipe(pipe_fd.as_mut_ptr()) } == -1 {
            eprintln!("bhshell: Could not create pipe");
            return 1;
        }
    }

    let pid = unsafe { libc::fork() };
    match pid {
        -1 => {
            eprintln!("bhshell: Could not create child process");
            return 1;
        }
        0 => {
            if let Some(_) = cmd.pipe_args.as_ref() {
                unsafe {
                    libc::close(pipe_fd[0]);
                    if libc::dup2(pipe_fd[1], libc::STDOUT_FILENO) == -1 {
                        eprintln!("bhshell: Could not redirect stdout");
                        libc::_exit(1);
                    }
                    libc::close(pipe_fd[1]);
                    if redirect_fd[1] != -1 {
                        libc::close(redirect_fd[0]);
                        libc::close(redirect_fd[1]);
                    }
                }
            }
            if let Some(_) = cmd.pipe_args.as_ref() && redirect_fd[1] != -1 {
                unsafe {
                    libc::close(redirect_fd[0]);
                    if libc::dup2(redirect_fd[1], libc::STDOUT_FILENO) == -1 {
                        eprintln!("bhshell: Could not redirect stdout to file");
                        libc::_exit(1);
                    }
                    libc::close(redirect_fd[1]);
                }
            }

            let status = unsafe { libc::execvp(command.as_ptr(), command.to_bytes_with_nul().as_ptr() as *const _) };
            if status == -1 {
                eprintln!("bhshell: Failed to execute command");
                libc::_exit(1);
            }
        }
        _ => {}
    }

    if let Some(_) = cmd.pipe_args.as_ref() {
        let pid_pipe = unsafe { libc::fork() };
        match pid_pipe {
            -1 => {
                eprintln!("bhshell: Could not create child process");
                return 1;
            }
            0 => {
                if redirect_fd[1] != -1 {
                    unsafe {
                        libc::close(redirect_fd[0]);
                        if libc::dup2(redirect_fd[1], libc::STDOUT_FILENO) == -1 {
                            eprintln!("bhshell: Could not redirect stdout to file");
                            libc::_exit(1);
                        }
                        libc::close(redirect_fd[1]);
                    }
                }

                unsafe {
                    libc::close(pipe_fd[1]);
                    if libc::dup2(pipe_fd[0], libc::STDIN_FILENO) == -1 {
                        eprintln!("bhshell: Could not redirect stdin");
                        libc::_exit(1);
                    }
                    libc::close(pipe_fd[0]);
                }

                let mut command_pipe = CString::new(cmd.pipe_args.join(" ")).expect("Failed to create CString");
                let status = unsafe { libc::execvp(command_pipe.as_ptr(), command_pipe.to_bytes_with_nul().as_ptr() as *const _) };
                if status == -1 {
                    eprintln!("bhshell: Failed to execute command");
                    libc::_exit(1);
                }
            }
            _ => {}
        }

        unsafe {
            libc::close(pipe_fd[0]);
            libc::close(pipe_fd[1]);
        }
        if let Some(file_name) = cmd.redirect_file_name.as_ref() {
            write_to_redirect(&redirect_fd, &cmd);
        }
        wait_for_child(pid_pipe);
        wait_for_child(pid);
    } else if let Some(_) = cmd.redirect_file_name.as_ref() {
        write_to_redirect(&redirect_fd, &cmd);
    }
    wait_for_child(pid);
    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() != 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }
    if let Err(err) = env::set_current_dir(&args[1]) {
        eprintln!("bhshell: {}", err);
        return 1;
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    BH_SHELL_BUILTIN_STR.iter().enumerate().for_each(|(i, &cmd)| {
        println!("\t {}. {}", i + 1, cmd);
    });
    1
}

/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_exit(_args: &[String]) -> i32 {
    0
}

/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> i32 {
    BH_SHELL_BUILTIN_STR.len() as i32
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(redirect_fd: &[std::os::fd::RawFd; 2], cmd: &Command) {
    if redirect_fd[1] == -1 {
        return;
    }

    let mut buffer = vec![0u8; 1024];
    let mut total_written = 0;
    while total_written < cmd.args.join(" ").len() {
        let written = unsafe { libc::read(redirect_fd[0], buffer.as_mut_ptr() as *mut _, buffer.len() as _) };
        if written == -1 {
            eprintln!("bhshell: Could not read from pipe");
            break;
        }
        if written == 0 {
            break;
        }
        if unsafe { libc::write(redirect_fd[1], buffer.as_ptr() as *const _, written as _) } == -1 {
            eprintln!("bhshell: Could not write to file");
            break;
        }
        total_written += written as usize;
    }

    unsafe {
        libc::close(redirect_fd[0]);
        libc::close(redirect_fd[1]);
    }
}

fn wait_for_child(pid: pid_t) {
    let mut status = 0;
    unsafe {
        libc::waitpid(pid, &mut status, 0);
    }
}
