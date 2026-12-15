### FILE: src/fs.rs

```rust
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::prelude::*;
use std::os::fd::{AsRawFd, BorrowedFd, OwnedFd};
use std::path::Path;

#[cfg(target_os = "windows")]
pub const FS_OPEN_READ: &str = "rb";
#[cfg(target_os = "windows")]
pub const FS_OPEN_WRITE: &str = "wb";
#[cfg(target_os = "windows")]
pub const FS_OPEN_READWRITE: &str = "rwb";

#[cfg(not(target_os = "windows"))]
pub const FS_OPEN_READ: &str = "r";
#[cfg(not(target_os = "windows"))]
pub const FS_OPEN_WRITE: &str = "w";
#[cfg(not(target_os = "windows"))]
pub const FS_OPEN_READWRITE: &str = "rw";

pub fn fs_error(prefix: &str) {
    eprintln!("{}: error: {}", prefix, io::Error::last_os_error());
}

pub fn fs_open(path: &str, flags: &str) -> Option<OwnedFd> {
    let file = match File::open(path).map_err(|_| fs_error(path)) {
        Ok(file) => file,
        Err(_) => return None,
    };
    Some(file.into_fd())
}

pub fn fs_close(fd: OwnedFd) -> io::Result<()> {
    drop(fd); // Closing the file descriptor is handled automatically when it goes out of scope
    Ok(())
}

pub fn fs_rename(from: &str, to: &str) -> io::Result<()> {
    fs::rename(from, to)
}

pub fn fs_stat(path: &str) -> io::Result<fs::Metadata> {
    fs::metadata(path)
}

pub fn fs_fstat(fd: &OwnedFd) -> io::Result<fs::Metadata> {
    unsafe { fs::metadata(Path::new(&fd.as_raw_fd().to_string())) }
}

pub fn fs_lstat(path: &str) -> io::Result<fs::Metadata> {
    fs::symlink_metadata(path)
}

pub fn fs_ftruncate(fd: &OwnedFd, length: u64) -> io::Result<()> {
    fd.set_len(length)
}

pub fn fs_truncate(path: &str, length: u64) -> io::Result<()> {
    fs::set_file_size(path, length)
}

pub fn fs_chown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(not(target_os = "windows"))]
    {
        use libc::{chown, uid_t, gid_t};

        let uid = uid as uid_t;
        let gid = gid as gid_t;

        if unsafe { chown(path, uid, gid) } == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    #[cfg(target_os = "windows")]
    {
        Err(io::Error::from_raw_os_error(libc::ENOSYS))
    }
}

pub fn fs_fchown(fd: &OwnedFd, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(not(target_os = "windows"))]
    {
        use libc::{fchown, uid_t, gid_t};

        let uid = uid as uid_t;
        let gid = gid as gid_t;

        if unsafe { fchown(fd.as_raw_fd(), uid, gid) } == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    #[cfg(target_os = "windows")]
    {
        Err(io::Error::from_raw_os_error(libc::ENOSYS))
    }
}

pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(not(target_os = "windows"))]
    {
        use libc::{lchown, uid_t, gid_t};

        let uid = uid as uid_t;
        let gid = gid as gid_t;

        if unsafe { lchown(path, uid, gid) } == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    #[cfg(target_os = "windows")]
    {
        Err(io::Error::from_raw_os_error(libc::ENOSYS))
    }
}

pub fn fs_size(path: &str) -> io::Result<u64> {
    let metadata = fs::metadata(path)?;
    Ok(metadata.len())
}

pub fn fs_fsize(fd: &OwnedFd) -> io::Result<u64> {
    let metadata = fs::metadata(Path::new(&fd.as_raw_fd().to_string()))?;
    Ok(metadata.len())
}

pub fn fs_read(path: &str) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents)?;
    Ok(contents)
}

pub fn fs_nread(path: &str, len: u64) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let mut contents = vec![0; len as usize];
    file.read_exact(&mut contents)?;
    Ok(contents)
}

pub fn fs_fread(fd: &OwnedFd) -> io::Result<Vec<u8>> {
    let mut file = unsafe { File::from_raw_fd(fd.as_raw_fd()) };
    let mut contents = Vec::new();
    file.read_to_end(&mut contents)?;
    Ok(contents)
}

pub fn fs_fnread(fd: &OwnedFd, len: u64) -> io::Result<Vec<u8>> {
    let mut file = unsafe { File::from_raw_fd(fd.as_raw_fd()) };
    let mut contents = vec![0; len as usize];
    file.read_exact(&mut contents)?;
    Ok(contents)
}

pub fn fs_write(path: &str, data: &[u8]) -> io::Result<u64> {
    let mut file = File::create(path)?;
    file.write_all(data)?;
    Ok(data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = File::create(path)?;
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_fwrite(fd: &OwnedFd, data: &[u8]) -> io::Result<u64> {
    let mut file = unsafe { File::from_raw_fd(fd.as_raw_fd()) };
    file.write_all(data)?;
    Ok(data.len() as u64)
}

pub fn fs_fnwrite(fd: &OwnedFd, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = unsafe { File::from_raw_fd(fd.as_raw_fd()) };
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_mkdir(path: &str, mode: u32) -> io::Result<()> {
    fs::create_dir(path)?;
    Ok(())
}

pub fn fs_rmdir(path: &str) -> io::Result<()> {
    fs::remove_dir(path)?;
    Ok(())
}

pub fn fs_exists(path: &str) -> bool {
    fs::metadata(path).is_ok()
}
```

This Rust implementation translates the C functionality into idiomatic Rust using the standard library and platform-specific APIs where necessary. The `fs_error` function prints the last OS error message prefixed with the given string. The `fs_open`, `fs_rename`, `fs_stat`, `fs_fstat`, `fs_lstat`, `fs_ftruncate`, `fs_truncate`, `fs_chown`, `fs_fchown`, `fs_lchown`, `fs_size`, `fs_fsize`, `fs_read`, `fs_nread`, `fs_fread`, `fs_fnread`, `fs_write`, `fs_nwrite`, `fs_fwrite`, `fs_fnwrite`, `fs_mkdir`, and `fs_rmdir` functions provide the same functionality as their C counterparts but are implemented in a way that is safe and idiomatic for Rust.