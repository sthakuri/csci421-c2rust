use crate::input::{self, Command};
pub const BUF_SIZE: usize = 64;
/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut args: Vec<String> = Vec::new();
    let mut status = 1;

    loop {
        if let Some(current_dir) = std::env::current_dir().map(|p| p.to_string_lossy().into_owned()) {
            print!("[{}] $ ", current_dir);
            std::io::stdout().flush().unwrap();

            let line = input::bhshell_read_line();
            let cmd = input::bhshell_parse(&line);
            match cmd {
                None => {
                    println!("Invalid Command");
                    continue;
                }
                Some(mut cmd) => {
                    status = bhshell_execute(&mut cmd);
                    input::destroy_command(cmd);
                }
            }

            if status == 0 {
                break;
            }
        } else {
            eprintln!("Failed to get current directory");
            break;
        }
    }
}
/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    for (i, &builtin_cmd) in bhshell_builtin_str.iter().enumerate() {
        if cmd.args[0] == builtin_cmd {
            return match i {
                0 => bhshell_cd(&cmd.args),
                1 => bhshell_help(&cmd.args),
                2 => bhshell_exit(&cmd.args),
                _ => unreachable!(),
            };
        }
    }

    bhshell_launch(cmd)
}
/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child_pids = Vec::new();
    let mut redirect_fd: [std::os::unix::io::RawFd; 2] = [-1, -1];
    let mut pipe_fd: [std::os::unix::io::RawFd; 2] = [-1, -1];

    if let Some(file_name) = cmd.redirect_file_name.take() {
        if unsafe { libc::pipe(redirect_fd.as_mut_ptr()) } == -1 {
            eprintln!("bhshell: Could not create pipe for redirection");
            return 1;
        }
    }

    if let Some(args) = cmd.pipe_args.take() {
        if unsafe { libc::pipe(pipe_fd.as_mut_ptr()) } == -1 {
            eprintln!("bhshell: Could not create pipe for command chaining");
            return 1;
        }
    }

    match unsafe { libc::fork() } {
        -1 => {
            eprintln!("bhshell: Could not create child process");
            return 1;
        }
        0 => {
            if let Some(pipe_args) = cmd.pipe_args.take() {
                if unsafe { libc::close(pipe_fd[0]) } == -1 {
                    eprintln!("bhshell: Could not close pipe read end");
                }
                if unsafe { libc::dup2(pipe_fd[1], libc::STDOUT_FILENO) } == -1 {
                    eprintln!("bhshell: Could not redirect stdout for pipe");
                }
                if unsafe { libc::close(pipe_fd[1]) } == -1 {
                    eprintln!("bhshell: Could not close pipe write end");
                }
                if let Some(file_name) = cmd.redirect_file_name.take() {
                    if unsafe { libc::close(redirect_fd[0]) } == -1 {
                        eprintln!("bhshell: Could not close redirect read end");
                    }
                    if unsafe { libc::close(redirect_fd[1]) } == -1 {
                        eprintln!("bhshell: Could not close redirect write end");
                    }
                }
                match std::process::Command::new(&cmd.args[0]).args(&cmd.args[1..]).output() {
                    Ok(output) => {
                        if output.status.success() {
                            if let Err(e) = std::fs::write(file_name, output.stdout) {
                                eprintln!("Could not write to file: {}", e);
                            }
                        } else {
                            eprintln!("Process failed with status: {:?}", output.status);
                        }
                    }
                    Err(e) => eprintln!("Process failed: {}", e),
                }
                unsafe { libc::_exit(0) };
            }
            if let Some(file_name) = cmd.redirect_file_name.take() {
                if unsafe { libc::close(redirect_fd[0]) } == -1 {
                    eprintln!("bhshell: Could not close redirect read end");
                }
                if unsafe { libc::close(redirect_fd[1]) } == -1 {
                    eprintln!("bhshell: Could not close redirect write end");
                }
            }
            match std::process::Command::new(&cmd.args[0]).args(&cmd.args[1..]).output() {
                Ok(output) => {
                    if output.status.success() {
                        if let Err(e) = std::fs::write(file_name, output.stdout) {
                            eprintln!("Could not write to file: {}", e);
                        }
                    } else {
                        eprintln!("Process failed with status: {:?}", output.status);
                    }
                }
                Err(e) => eprintln!("Process failed: {}", e),
            }
            unsafe { libc::_exit(0) };
        }
        _ => {}
    }

    if let Some(pipe_args) = cmd.pipe_args.take() {
        if unsafe { libc::close(pipe_fd[1]) } == -1 {
            eprintln!("bhshell: Could not close pipe write end");
        }
        if unsafe { libc::dup2(pipe_fd[0], libc::STDIN_FILENO) } == -1 {
            eprintln!("bhshell: Could not redirect stdin for pipe");
        }
        if unsafe { libc::close(pipe_fd[0]) } == -1 {
            eprintln!("bhshell: Could not close pipe read end");
        }
        if let Some(file_name) = cmd.redirect_file_name.take() {
            if unsafe { libc::close(redirect_fd[0]) } == -1 {
                eprintln!("bhshell: Could not close redirect read end");
            }
            if unsafe { libc::close(redirect_fd[1]) } == -1 {
                eprintln!("bhshell: Could not close redirect write end");
            }
        }
        match std::process::Command::new(&pipe_args[0]).args(&pipe_args[1..]).output() {
            Ok(output) => {
                if output.status.success() {
                    if let Err(e) = std::fs::write(file_name, output.stdout) {
                        eprintln!("Could not write to file: {}", e);
                    }
                } else {
                    eprintln!("Process failed with status: {:?}", output.status);
                }
            }
            Err(e) => eprintln!("Process failed: {}", e),
        }
        unsafe { libc::_exit(0) };
    } else if let Some(file_name) = cmd.redirect_file_name.take() {
        if unsafe { libc::close(redirect_fd[0]) } == -1 {
            eprintln!("bhshell: Could not close redirect read end");
        }
        if unsafe { libc::close(redirect_fd[1]) } == -1 {
            eprintln!("bhshell: Could not close redirect write end");
        }
        match std::process::Command::new(&cmd.args[0]).args(&cmd.args[1..]).output() {
            Ok(output) => {
                if output.status.success() {
                    if let Err(e) = std::fs::write(file_name, output.stdout) {
                        eprintln!("Could not write to file: {}", e);
                    }
                } else {
                    eprintln!("Process failed with status: {:?}", output.status);
                }
            }
            Err(e) => eprintln!("Process failed: {}", e),
        }
        unsafe { libc::_exit(0) };
    }

    for pid in child_pids {
        unsafe {
            while libc::waitpid(pid, std::ptr::null_mut(), 0) == -1 && errno::errno() == libc::EINTR {}
        }
    }

    1
}
/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() != 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }

    if let Err(e) = std::env::set_current_dir(&args[1]) {
        eprintln!("bhshell: {}", e);
        return 1;
    }

    1
}
/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");

    for (i, &builtin_cmd) in bhshell_builtin_str.iter().enumerate() {
        println!("\t {}.", i + 1);
    }

    1
}
/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_exit(_args: &[String]) -> i32 {
    0
}
/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> i32 {
    bhshell_builtin_str.len() as i32
}
/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(redirect_fd: &mut [i32; 2], cmd: &mut Command) {
    let mut buffer = String::new();
    if let Some(ref mut file_name) = cmd.redirect_file_name {
        let mut file = std::fs::File::create(file_name).expect("Could not open file for writing");
        file.write_all(&buffer.as_bytes()).expect("Could not write to file");
    }
}
