use crate::input::Command;
pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut cmd = Command::default();
    let mut status = 1;

    loop {
        let dir = std::env::current_dir().unwrap_or_else(|_| "/".to_string());
        println!("{} $ ", dir.display());

        let line = bhshell_read_line();
        let mut cmd = bhshell_parse(&line);

        if cmd.args.is_empty() {
            continue;
        }

        status = bhshell_execute(&mut cmd);

        destroy_command(&mut cmd);
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    if let Some(index) = bhshell_builtin_str().iter().position(|&b| b == &cmd.args[0]) {
        match bhshell_builtin_func()[index](cmd.args.as_mut_slice()) {
            Ok(status) => return status,
            Err(_) => return 1,
        }
    }

    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut args = vec![cmd.args[0].clone()];
    args.extend_from_slice(&cmd.args[1..]);

    let mut pipe_fd = None;
    let mut redirect_fd = None;

    if let Some(ref filename) = cmd.redirect_file_name {
        redirect_fd = Some(xmalloc(BUF_SIZE));
        unsafe { libc::close((*redirect_fd.as_mut_ptr())[1]); }

        let mut buf = [0u8; BUF_SIZE];
        loop {
            let result = unsafe { libc::read((*redirect_fd.as_mut_ptr())[0], buf.as_mut_ptr() as _, BUF_SIZE) };
            if result == -1 {
                break;
            }
            let n = result as usize;
            if n == 0 {
                break;
            }
            args.push(String::from_utf8_lossy(&buf[..n]).into_owned());
        }
        unsafe { libc::close((*redirect_fd.as_mut_ptr())[0]); }
    }

    if let Some(ref pipe_args) = cmd.pipe_args {
        pipe_fd = Some([0, 0]);
        unsafe {
            if libc::pipe(pipe_fd.as_mut_ptr() as *mut _) == -1 {
                eprintln!("bhshell: Could not create pipe");
                return 1;
            }
        }

        let mut child_pid = unsafe { libc::fork() };
        if child_pid == -1 {
            eprintln!("bhshell: Could not create child process");
            return 1;
        } else if child_pid == 0 {
            unsafe { libc::close(pipe_fd.unwrap()[0]); }
            if libc::dup2(pipe_fd.unwrap()[1], libc::STDOUT_FILENO) == -1 {
                eprintln!("bhshell: Could not redirect stdout");
                return 1;
            }
            unsafe { libc::close(pipe_fd.unwrap()[1]); }

            if let Some(ref redirect_fd) = redirect_fd {
                unsafe { libc::close(*redirect_fd); }
            }

            if let Err(_) = std::process::Command::new(&args[0])
                .args(&args[1..])
                .output() {
                eprintln!("bhshell");
                return 1;
            }

            unsafe { libc::exit(libc::EXIT_FAILURE); }
        }
    }

    let mut child_pid = unsafe { libc::fork() };
    if child_pid == -1 {
        eprintln!("bhshell: Could not create child process");
        return 1;
    } else if child_pid == 0 {
        if let Some(ref pipe_fd) = pipe_fd {
            unsafe { libc::close(pipe_fd[0]); }
            if libc::dup2(pipe_fd[1], libc::STDIN_FILENO) == -1 {
                eprintln!("bhshell: Could not redirect stdin");
                return 1;
            }
            unsafe { libc::close(pipe_fd[1]); }

            if let Some(ref redirect_fd) = redirect_fd {
                unsafe { libc::close(*redirect_fd); }
            }
        }

        if let Some(ref redirect_fd) = redirect_fd {
            write_to_redirect(redirect_fd, &cmd);
        }

        if let Err(_) = std::process::Command::new(&args[0])
            .args(&args[1..])
            .output() {
            eprintln!("bhshell");
            return 1;
        }

        unsafe { libc::exit(libc::EXIT_FAILURE); }
    }

    if let Some(ref pipe_fd) = pipe_fd {
        let mut child_pipe_pid = unsafe { libc::fork() };
        if child_pipe_pid == -1 {
            eprintln!("bhshell: Could not create child process");
            return 1;
        } else if child_pipe_pid == 0 {
            if let Some(ref redirect_fd) = redirect_fd {
                unsafe { libc::close(*redirect_fd); }
            }

            unsafe { libc::close(pipe_fd[1]); }
            if libc::dup2(pipe_fd[0], libc::STDIN_FILENO) == -1 {
                eprintln!("bhshell: Could not redirect stdin");
                return 1;
            }
            unsafe { libc::close(pipe_fd[0]); }

            if let Err(_) = std::process::Command::new(&cmd.pipe_args[0])
                .args(&cmd.pipe_args[1..])
                .output() {
                eprintln!("bhshell");
                return 1;
            }

            unsafe { libc::exit(libc::EXIT_FAILURE); }
        }

        unsafe { libc::close(pipe_fd[0]); }
        unsafe { libc::close(pipe_fd[1]); }

        if let Some(ref redirect_fd) = redirect_fd {
            write_to_redirect(redirect_fd, &cmd);
        }

        let mut status = 0;
        unsafe {
            while libc::waitpid(child_pipe_pid, &mut status, 0) == -1 && errno::errno() == libc::EINTR {}
            while libc::waitpid(child_pid, &mut status, 0) == -1 && errno::errno() == libc::EINTR {}
        }
    } else if let Some(ref redirect_fd) = redirect_fd {
        write_to_redirect(redirect_fd, &cmd);
    }

    let mut status = 0;
    unsafe {
        while libc::waitpid(child_pid, &mut status, 0) == -1 && errno::errno() == libc::EINTR {}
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

    if let Err(e) = std::fs::change_dir(&args[1]) {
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

    for (i, cmd) in bhshell_builtin_str().iter().enumerate() {
        println!("\t {}.", i + 1);
        println!("\t {}", cmd);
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
    bhshell_builtin_str().len() as i32
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(redirect_fd: &[i32], cmd: &Command) {
    let output = std::process::Command::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .output()
        .expect("Failed to execute command");

    if let Some(data) = output.stdout.get(..output.status.success() as usize) {
        let s = String::from_utf8_lossy(data).into_owned();
        std::fs::write(redirect_fd[1], s).expect("Failed to write to file");
    }
}

const BH_SHELL_BUILTIN_STR: [&str; 3] = ["cd", "help", "exit"];
const BH_SHELL_BUILTIN_FUNC: [fn(&[String]) -> Result<(), Box<dyn std::error::Error>>; 3] = [
    bhshell_cd,
    bhshell_help,
    bhshell_exit,
];

fn bhshell_builtin_str() -> &'static [&str] {
    &BH_SHELL_BUILTIN_STR
}

fn bhshell_builtin_func() -> &'static [fn(&[String]) -> Result<(), Box<dyn std::error::Error>>] {
    &BH_SHELL_BUILTIN_FUNC
}
