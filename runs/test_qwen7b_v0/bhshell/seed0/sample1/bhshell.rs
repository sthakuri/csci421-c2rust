use crate::input::{self, Command};
pub const BUF_SIZE: usize = 64;
/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    loop {
        let dir = std::env::current_dir().unwrap_or_else(|_| panic!("Failed to get current directory"));
        println!("[{}] $ ", dir.display());

        let line = input::bhshell_read_line();
        let mut cmd = input::bhshell_parse(&line);
        if cmd.args.is_empty() {
            continue;
        }

        match execute_command(&cmd) {
            Ok(status) => if status == 0 {
                break;
            },
            Err(_) => continue,
        }
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
fn execute_command(cmd: &mut Command) -> Result<i32, ()> {
    if cmd.args.is_empty() {
        return Ok(1);
    }

    if let Some(index) = bhshell_num_builtins() as usize.checked_sub(1) {
        if cmd.args[0] == bhshell_builtin_str[index] {
            return match bhshell_builtin_func[index](cmd.args.as_mut_slice()) {
                Ok(status) => Ok(status),
                Err(_) => Err(()),
            };
        }
    }

    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
fn bhshell_launch(cmd: &mut Command) -> Result<i32, ()> {
    let (mut redirect_fd, redirect) = if let Some(file_name) = &cmd.redirect_file_name {
        let redirect_fd = std::os::unix::io::AsRawFd::as_raw_fd(std::fs::File::create(file_name).map_err(|_| ())?);
        (vec![0, redirect_fd], Some(redirect_fd))
    } else {
        (Vec::new(), None)
    };

    let (mut pipe_fd, pipe) = if let Some(args) = &cmd.pipe_args {
        let pipe_fd = vec![
            std::os::unix::io::AsRawFd::as_raw_fd(std::process::Stdio::piped()),
            std::os::unix::io::AsRawFd::as_raw_fd(std::process::Stdio::piped()),
        ];
        let mut child = std::process::Command::new(&args[0])
            .args(&args[1..])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::from(pipe_fd[1]))
            .spawn()
            .map_err(|_| ())?;
        child.stdin.take().unwrap();
        (pipe_fd, Some(child))
    } else {
        (Vec::new(), None)
    };

    let mut child = std::process::Command::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .stdin(if pipe_fd.is_empty() { std::process::Stdio::inherit() } else { std::process::Stdio::from(pipe_fd[0]) })
        .stdout(if redirect_fd.is_empty() { std::process::Stdio::inherit() } else { std::process::Stdio::from(redirect_fd[1]) })
        .spawn()
        .map_err(|_| ())?;

    if !pipe_fd.is_empty() {
        let mut child2 = std::process::Command::new(&pipe.unwrap().args()[0])
            .args(&pipe.unwrap().args()[1..])
            .stdin(std::process::Stdio::from(pipe.unwrap().take_stdin().unwrap()))
            .stdout(std::process::Stdio::piped())
            .spawn()
            .map_err(|_| ())?;
        child2.stdout.take().unwrap();
        child.stdin = Some(child2.stdin.take().unwrap());
    }

    if !redirect_fd.is_empty() {
        let mut buf = [0u8; 1024];
        while let Some(bytes_read) = child.stdout.read(&mut buf).map_err(|_| ())? {
            if bytes_read == 0 {
                break;
            }
            redirect_fd[0].write_all(&buf[..bytes_read]).map_err(|_| ())?;
        }
        child.wait().map_err(|_| ())?;
    } else {
        child.wait().map_err(|_| ())?;
    }

    Ok(child.status.code().unwrap_or(-1))
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() != 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }

    std::env::set_current_dir(&args[1]).map_err(|_| {
        eprintln!("bhshell: could not change directory to {:?}", args[1]);
        1
    }).ok()
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");

    for (i, cmd) in bhshell_builtin_str.iter().enumerate() {
        println!("\t {}.{:?}", i + 1, cmd);
    }

    1
}

/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
fn bhshell_exit(_args: &[String]) -> i32 {
    0
}

/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> i32 {
    bhshell_builtin_str.len() as i32
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
fn write_to_redirect(redirect_fd: &mut [i32; 2], cmd: &mut Command) {
    let mut buf = [0u8; 1024];
    while let Some(bytes_read) = cmd.stdout.read(&mut buf).map_err(|_| ()).unwrap_or(0) {
        if bytes_read == 0 {
            break;
        }
        redirect_fd[0].write_all(&buf[..bytes_read]).map_err(|_| ()).unwrap();
    }
    cmd.stdout.shutdown(std::net::Shutdown::Both).unwrap();
}
