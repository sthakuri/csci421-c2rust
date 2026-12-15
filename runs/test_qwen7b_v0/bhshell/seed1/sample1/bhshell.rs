use crate::input::Command;
pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;
    let mut last_dir = std::env::current_dir().expect("Failed to get current directory");

    loop {
        print!("[{}] $ ", last_dir.display());
        io::stdout().flush().unwrap();

        let line = bhshell_read_line();
        let cmd = bhshell_parse(&line);
        if cmd.args.is_empty() {
            continue;
        }

        status = bhshell_execute(&mut cmd);
        last_dir = std::env::current_dir().expect("Failed to get current directory");
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    match cmd.args.first() {
        Some(&arg) => {
            if arg == "cd" {
                return bhshell_cd(&cmd.args[1..]);
            } else if arg == "help" {
                return bhshell_help(&cmd.args[1..]);
            } else if arg == "exit" {
                return bhshell_exit(&cmd.args[1..]);
            }
        },
        None => {}
    }

    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child_stdin = Vec::new();
    let mut child_stdout = Vec::new();
    let mut parent_stdin = Vec::new();

    if let Some(filename) = &cmd.redirect_file_name {
        let mut file = File::create(filename).expect("Failed to open file for writing");
        file.write_all(b"").expect("Failed to clear file");
    }

    if let Some(pipe_args) = &cmd.pipe_args {
        let mut child_pids = vec![fork().expect("Failed to fork")];

        if child_pids[0] == 0 {
            // Child process for piping
            let mut output = io::BufWriter::new(io::Cursor::new(&mut parent_stdin));
            io::copy(&mut io::stdin(), &mut output).expect("Failed to read from stdin and write to buffer");
        } else {
            // Parent process for piping
            let mut child_stdin = io::BufReader::new(io::Cursor::new(parent_stdin));

            unsafe {
                let mut pid = fork().expect("Failed to fork");
                if pid == 0 {
                    // Second child process for final command
                    let mut output = io::BufWriter::new(File::create(&cmd.redirect_file_name.unwrap()).expect("Failed to open file for writing"));
                    io::copy(&mut child_stdin, &mut output).expect("Failed to read from pipe and write to file");
                    exit(0);
                } else {
                    waitpid(pid, None, 0).expect("Failed to wait for second child process");
                }
            }

            child_pids.push(child_pids.pop().unwrap());
        }

        for &pid in &child_pids {
            waitpid(pid, None, 0).expect("Failed to wait for child process");
        }

        return 1;
    } else if let Some(filename) = &cmd.redirect_file_name {
        let mut file = File::create(&filename).expect("Failed to open file for writing");
        file.write_all(b"").expect("Failed to clear file");
    }

    unsafe {
        let pid = fork().expect("Failed to fork");
        if pid == 0 {
            // Child process
            if let Some(filename) = &cmd.redirect_file_name {
                let mut file = File::create(&filename).expect("Failed to open file for writing");
                let mut output = io::BufWriter::new(file);
                io::copy(&mut io::stdout(), &mut output).expect("Failed to read from stdout and write to file");
            } else {
                let mut output = io::BufWriter::new(io::stdout());
                io::copy(&mut io::stdout(), &mut output).expect("Failed to read from stdout and write to buffer");
            }

            let mut args: Vec<CString> = cmd.args.iter().map(|s| CString::new(s.clone()).unwrap()).collect();
            args.push(CString::null());

            execvp(&args[0], &args[0]).expect("Failed to execute command");
            exit(1);
        } else {
            waitpid(pid, None, 0).expect("Failed to wait for child process");
        }
    }

    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.is_empty() {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }

    if chdir(&args[0]).is_err() {
        eprintln!("bhshell: could not change directory to {}", args[0]);
        return 1;
    }

    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    
    let builtins = ["cd", "help", "exit"];
    for (i, &builtin) in builtins.iter().enumerate() {
        println!("\t {}.", i + 1);
        print!("{}\n", builtin);
    }

    1
}

/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_exit(_args: &[String]) -> i32 {
    exit(0);
}

/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> i32 {
    3
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(_redirect_fd: &mut [i32; 2], _cmd: &mut Command) {
    unimplemented!()
}
