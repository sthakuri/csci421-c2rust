### FILE: src/fs.rs
```rust
use std::fs;
use std::os::fd::{AsRawFd, OwnedFd};
use std::io::{self, Read, Write, Seek, SeekFrom};
use std::ffi::CString;
use std::ptr;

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

#[cfg(not(target_os = "windows"))]
use libc::{chown, fchown, lchown};

#[cfg(target_os = "windows")]
fn fs_error(s: &str) {
    eprintln!("fs: {}: error: {}", s, io::Error::last_os_error());
}

#[cfg(not(target_os = "windows"))]
fn fs_error(s: &str) {
    let c_str = CString::new(format!("fs: {}: error", s)).unwrap();
    unsafe {
        libc::perror(c_str.as_ptr());
    }
}

pub fn fs_open(path: &str, flags: &str) -> Option<OwnedFd> {
    fs::OpenOptions::new()
        .read(flags.contains('r'))
        .write(flags.contains('w'))
        .append(flags.contains('a'))
        .open(path)
        .map(|f| OwnedFd::from(f.into_raw_fd()))
        .ok()
}

pub fn fs_close(fd: OwnedFd) -> io::Result<()> {
    fd.into_raw_fd();
    Ok(())
}

pub fn fs_rename(from: &str, to: &str) -> io::Result<()> {
    fs::rename(from, to)
}

pub fn fs_stat(path: &str) -> io::Result<fs::Metadata> {
    fs::metadata(path)
}

pub fn fs_fstat(fd: &OwnedFd) -> io::Result<fs::Metadata> {
    fs::File::from(fd.try_clone()?).metadata()
}

pub fn fs_lstat(path: &str) -> io::Result<fs::Metadata> {
    #[cfg(target_os = "windows")]
    {
        fs::symlink_metadata(path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        use std::os::unix::fs::MetadataExt;
        fs::symlink_metadata(path)
    }
}

pub fn fs_ftruncate(fd: &OwnedFd, length: u64) -> io::Result<()> {
    fs::File::from(fd.try_clone()?)?.set_len(length)
}

pub fn fs_truncate(path: &str, length: u64) -> io::Result<()> {
    fs::File::create(path)?.set_len(length)
}

pub fn fs_chown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Err(io::Error::new(io::ErrorKind::Other, "ENOSYS"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        unsafe { chown(path, uid as libc::uid_t, gid as libc::gid_t) };
        if libc::errno() == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
}

pub fn fs_fchown(fd: &OwnedFd, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Err(io::Error::new(io::ErrorKind::Other, "ENOSYS"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let raw_fd = fd.as_raw_fd();
        unsafe { fchown(raw_fd, uid as libc::uid_t, gid as libc::gid_t) };
        if libc::errno() == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
}

pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Err(io::Error::new(io::ErrorKind::Other, "ENOSYS"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        unsafe { lchown(path, uid as libc::uid_t, gid as libc::gid_t) };
        if libc::errno() == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }
}

pub fn fs_size(path: &str) -> io::Result<u64> {
    let file = fs::File::open(path)?;
    file.metadata()?.len().try_into().map_err(|_| io::Error::new(io::ErrorKind::Other, "Invalid file size"))
}

pub fn fs_fsize(fd: &OwnedFd) -> io::Result<u64> {
    let file = fs::File::from(fd.try_clone()?);
    file.seek(SeekFrom::End(0))?.try_into().map_err(|_| io::Error::new(io::ErrorKind::Other, "Invalid file size"))
}

pub fn fs_read(path: &str) -> io::Result<Vec<u8>> {
    fs::read(path)
}

pub fn fs_nread(path: &str, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut buffer = vec![0; len as usize];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_fread(fd: &OwnedFd) -> io::Result<Vec<u8>> {
    let mut file = fs::File::from(fd.try_clone()?);
    let size = fs_fsize(fd)?;
    let mut buffer = vec![0; size as usize];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_fnread(fd: &OwnedFd, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::from(fd.try_clone()?);
    let mut buffer = vec![0; len as usize];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_write(path: &str, data: &[u8]) -> io::Result<u64> {
    fs_nwrite(path, data, data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = fs::File::create(path)?;
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_fwrite(fd: &OwnedFd, data: &[u8]) -> io::Result<u64> {
    fs_fnwrite(fd, data, data.len() as u64)
}

pub fn fs_fnwrite(fd: &OwnedFd, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = fs::File::from(fd.try_clone()?);
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_mkdir(path: &str, mode: u32) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        fs::create_dir(path)?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(mode).create(path)?;
        Ok(())
    }
}

pub fn fs_rmdir(path: &str) -> io::Result<()> {
    fs::remove_dir(path)
}

pub fn fs_exists(path: &str) -> bool {
    fs::metadata(path).is_ok()
}
```

This translation maintains the public interface as defined, providing safe Rust equivalents for the given C functions. It handles file operations, metadata retrieval, and directory manipulation using Rust's standard library. For operations not supported on Windows (like `chown`, `fchown`, `lchown`), it returns an error indicating the operation is not supported (`ENOSYS`).