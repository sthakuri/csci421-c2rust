### FILE: src/fs.rs
```rust
use std::fs;
use std::os::fd::{AsRawFd, OwnedFd};
use std::io::{self, Read, Write};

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

fn fs_error(s: &str) {
    eprintln!("fs: {}: error", s);
}

pub fn fs_open(path: &str, flags: &str) -> Option<OwnedFd> {
    match fs::OpenOptions::new().read(true).open(path) {
        Ok(file) => Some(OwnedFd::from(file)),
        Err(_) => None,
    }
}

pub fn fs_close(fd: OwnedFd) -> io::Result<()> {
    fd.into_file().sync_all()?;
    drop(fd);
    Ok(())
}

pub fn fs_rename(from: &str, to: &str) -> io::Result<()> {
    fs::rename(from, to)
}

pub fn fs_stat(path: &str) -> io::Result<fs::Metadata> {
    fs::metadata(path)
}

pub fn fs_fstat(fd: &OwnedFd) -> io::Result<fs::Metadata> {
    fs::metadata(fd.as_raw_fd())
}

pub fn fs_lstat(path: &str) -> io::Result<fs::Metadata> {
    fs::symlink_metadata(path)
}

pub fn fs_ftruncate(fd: &OwnedFd, length: u64) -> io::Result<()> {
    fd.into_file().set_len(length)?;
    Ok(())
}

pub fn fs_truncate(path: &str, length: u64) -> io::Result<()> {
    fs::File::create(path)?.set_len(length)?;
    Ok(())
}

pub fn fs_chown(_path: &str, _uid: u32, _gid: u32) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Operation not supported"))
}

pub fn fs_fchown(_fd: &OwnedFd, _uid: u32, _gid: u32) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Operation not supported"))
}

pub fn fs_lchown(_path: &str, _uid: u32, _gid: u32) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Operation not supported"))
}

pub fn fs_size(path: &str) -> io::Result<u64> {
    let metadata = fs::metadata(path)?;
    Ok(metadata.len())
}

pub fn fs_fsize(fd: &OwnedFd) -> io::Result<u64> {
    let metadata = fs::metadata(fd.as_raw_fd())?;
    Ok(metadata.len())
}

pub fn fs_read(path: &str) -> io::Result<Vec<u8>> {
    fs::read(path)
}

pub fn fs_nread(path: &str, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut buf = vec![0; len as usize];
    file.read_exact(&mut buf)?;
    Ok(buf)
}

pub fn fs_fread(fd: &OwnedFd) -> io::Result<Vec<u8>> {
    let mut file = unsafe { std::fs::File::from_raw_fd(fd.as_raw_fd()) };
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;
    Ok(buf)
}

pub fn fs_fnread(fd: &OwnedFd, len: u64) -> io::Result<Vec<u8>> {
    let mut file = unsafe { std::fs::File::from_raw_fd(fd.as_raw_fd()) };
    let mut buf = vec![0; len as usize];
    file.read_exact(&mut buf)?;
    Ok(buf)
}

pub fn fs_write(path: &str, data: &[u8]) -> io::Result<u64> {
    fs::write(path, data)?;
    Ok(data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> io::Result<u64> {
    fs::write(path, &data[..len as usize])?;
    Ok(len)
}

pub fn fs_fwrite(fd: &OwnedFd, data: &[u8]) -> io::Result<u64> {
    let mut file = unsafe { std::fs::File::from_raw_fd(fd.as_raw_fd()) };
    file.write_all(data)?;
    Ok(data.len() as u64)
}

pub fn fs_fnwrite(fd: &OwnedFd, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = unsafe { std::fs::File::from_raw_fd(fd.as_raw_fd()) };
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_mkdir(path: &str, mode: u32) -> io::Result<()> {
    fs::create_dir_with(path, mode)?;
    Ok(())
}

pub fn fs_rmdir(path: &str) -> io::Result<()> {
    fs::remove_dir(path)
}

pub fn fs_exists(path: &str) -> bool {
    fs::metadata(path).is_ok()
}
```