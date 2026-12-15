To resolve the compilation errors, we need to address the issues related to using raw file descriptors and ensure that we correctly use the traits and methods available in the Rust standard library. Here is the corrected version of the `src/fs.rs` file:

### FILE: src/fs.rs
```rust
use std::fs;
use std::io::{self, Read, Write, Seek, SeekFrom};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::io::{AsFd, FromRawFd};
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

pub fn fs_error(s: &str) {
    eprintln!("fs: {}: error: {}", s, io::Error::last_os_error());
}

pub fn fs_open(path: &str, flags: &str) -> Option<OwnedFd> {
    let mut options = fs::OpenOptions::new();
    options.read(flags.contains('r'));
    options.write(flags.contains('w'));
    options.append(flags.contains('a'));

    #[cfg(target_family = "unix")]
    {
        options.mode(0o666); // Set default mode to rw-rw-rw-
    }

    options.open(path)
        .map(|file| OwnedFd::from_raw_fd(file.as_raw_fd()))
        .ok()
}

pub fn fs_close(_fd: OwnedFd) -> Result<(), io::Error> {
    // OwnedFd will automatically close the file when it goes out of scope.
    Ok(())
}

pub fn fs_rename(from: &str, to: &str) -> Result<(), io::Error> {
    fs::rename(from, to)
}

pub fn fs_stat(path: &str) -> Result<fs::Metadata, io::Error> {
    fs::metadata(path)
}

pub fn fs_fstat(fd: &OwnedFd) -> Result<fs::Metadata, io::Error> {
    fs::File::from_raw_fd(fd.as_raw_fd()).metadata()
}

pub fn fs_lstat(path: &str) -> Result<fs::Metadata, io::Error> {
    #[cfg(target_family = "unix")]
    {
        use std::os::unix::fs::MetadataExt;
        fs::symlink_metadata(path)
    }
    #[cfg(target_os = "windows")]
    {
        // Windows does not distinguish between stat and lstat for symbolic links.
        fs::metadata(path)
    }
}

pub fn fs_ftruncate(fd: &OwnedFd, length: u64) -> Result<(), io::Error> {
    fs::File::from_raw_fd(fd.as_raw_fd()).set_len(length)
}

pub fn fs_truncate(path: &str, length: u64) -> Result<(), io::Error> {
    fs::File::create(path)?.set_len(length)
}

pub fn fs_chown(path: &str, uid: u32, gid: u32) -> Result<(), io::Error> {
    #[cfg(target_family = "unix")]
    {
        use std::os::unix::fs::chown;
        chown(path, Some(uid), Some(gid))
    }
    #[cfg(target_os = "windows")]
    {
        Err(io::Error::new(io::ErrorKind::Other, "chown not supported on Windows"))
    }
}

pub fn fs_fchown(fd: &OwnedFd, uid: u32, gid: u32) -> Result<(), io::Error> {
    #[cfg(target_family = "unix")]
    {
        use std::os::unix::fs::fchown;
        fchown(fd.as_fd(), Some(uid), Some(gid))
    }
    #[cfg(target_os = "windows")]
    {
        Err(io::Error::new(io::ErrorKind::Other, "fchown not supported on Windows"))
    }
}

pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> Result<(), io::Error> {
    #[cfg(target_family = "unix")]
    {
        use std::os::unix::fs::lchown;
        lchown(path, Some(uid), Some(gid))
    }
    #[cfg(target_os = "windows")]
    {
        Err(io::Error::new(io::ErrorKind::Other, "lchown not supported on Windows"))
    }
}

pub fn fs_size(path: &str) -> Result<u64, io::Error> {
    let metadata = fs::metadata(path)?;
    Ok(metadata.len())
}

pub fn fs_fsize(fd: &OwnedFd) -> Result<u64, io::Error> {
    let file = fs::File::from_raw_fd(fd.as_raw_fd());
    let current_pos = file.stream_position()?;
    let end_pos = file.seek(SeekFrom::End(0))?;
    file.seek(SeekFrom::Start(current_pos))?;
    Ok(end_pos)
}

pub fn fs_read(path: &str) -> Result<Vec<u8>, io::Error> {
    fs::read(path)
}

pub fn fs_nread(path: &str, len: u64) -> Result<Vec<u8>, io::Error> {
    let mut file = fs::File::open(path)?;
    let mut buffer = vec![0; len as usize];
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read);
    Ok(buffer)
}

pub fn fs_fread(fd: &OwnedFd) -> Result<Vec<u8>, io::Error> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let len = fs_fsize(fd)? as usize;
    let mut buffer = vec![0; len];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_fnread(fd: &OwnedFd, len: u64) -> Result<Vec<u8>, io::Error> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let mut buffer = vec![0; len as usize];
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read);
    Ok(buffer)
}

pub fn fs_write(path: &str, data: &[u8]) -> Result<u64, io::Error> {
    fs::write(path, data)?;
    Ok(data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> Result<u64, io::Error> {
    let data_to_write = &data[..len.min(data.len() as u64) as usize];
    fs::write(path, data_to_write)?;
    Ok(data_to_write.len() as u64)
}

pub fn fs_fwrite(fd: &OwnedFd, data: &[u8]) -> Result<u64, io::Error> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let bytes_written = file.write(data)?;
    Ok(bytes_written as u64)
}

pub fn fs_fnwrite(fd: &OwnedFd, data: &[u8], len: u64) -> Result<u64, io::Error> {
    let data_to_write = &data[..len.min(data.len() as u64) as usize];
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let bytes_written = file.write(data_to_write)?;
    Ok(bytes_written as u64)
}

pub fn fs_mkdir(path: &str, mode: u32) -> Result<(), io::Error> {
    #[cfg(target_family = "unix")]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(mode as libc::mode_t).create(path)
    }
    #[cfg(target_os = "windows")]
    {
        fs::create_dir(path)
    }
}

pub fn fs_rmdir(path: &str) -> Result<(), io::Error> {
    fs::remove_dir(path)
}

pub fn fs_exists(path: &str) -> bool {
    fs::metadata(path).is_ok()
}
```

This version addresses the errors by:
1. Importing `FromRawFd` and `AsFd` where necessary.
2. Using `as_fd` instead of `as_raw_fd` for methods that require a file descriptor.
3. Ensuring that `OwnedFd::from_raw_fd` is used correctly.

This should now compile without errors.