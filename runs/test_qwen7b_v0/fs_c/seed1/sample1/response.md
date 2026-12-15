### FILE: src/fs.rs
```rust
use std::fs;
use std::io::{self, Read};
use std::os::fd;
use std::os::unix::fs::MetadataExt;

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
    eprintln!("{}: {}", prefix, io::Error::last_os_error());
}

pub fn fs_open(path: &str, flags: &str) -> Option<fd::OwnedFd> {
    match fs::File::options().read(flags.contains('r')).write(flags.contains('w')).open(path) {
        Ok(file) => Some(file.into()),
        Err(_) => None,
    }
}

pub fn fs_close(fd: fd::OwnedFd) -> io::Result<()> {
    fd.try_into_inner()?.close()
}

pub fn fs_rename(from: &str, to: &str) -> io::Result<()> {
    fs::rename(from, to)
}

pub fn fs_stat(path: &str) -> io::Result<fs::Metadata> {
    fs::metadata(path)
}

pub fn fs_fstat(fd: &fd::OwnedFd) -> io::Result<fs::Metadata> {
    let file = fd.try_clone()?.into_inner()?;
    file.metadata()
}

pub fn fs_lstat(path: &str) -> io::Result<fs::Metadata> {
    fs::symlink_metadata(path)
}

pub fn fs_ftruncate(fd: &fd::OwnedFd, length: u64) -> io::Result<()> {
    fd.try_clone()?.into_inner()?.set_len(length)
}

pub fn fs_truncate(path: &str, length: u64) -> io::Result<()> {
    fs::OpenOptions::new().write(true).open(path)?.set_len(length)
}

pub fn fs_chown(_path: &str, _uid: u32, _gid: u32) -> io::Result<()> {
    Err(io::Error::from_raw_os_error(libc::ENOSYS))
}

pub fn fs_fchown(_fd: &fd::OwnedFd, _uid: u32, _gid: u32) -> io::Result<()> {
    Err(io::Error::from_raw_os_error(libc::ENOSYS))
}

pub fn fs_lchown(_path: &str, _uid: u32, _gid: u32) -> io::Result<()> {
    Err(io::Error::from_raw_os_error(libc::ENOSYS))
}

pub fn fs_size(path: &str) -> io::Result<u64> {
    fs::metadata(path)?.len()
}

pub fn fs_fsize(fd: &fd::OwnedFd) -> io::Result<u64> {
    let metadata = fd.try_clone()?.into_inner()?.metadata()?;
    Ok(metadata.len())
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

pub fn fs_fread(fd: &fd::OwnedFd) -> io::Result<Vec<u8>> {
    let mut file = fd.try_clone()?.into_inner()?;
    let mut buffer = Vec::with_capacity(4096);
    file.read_to_end(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_fnread(fd: &fd::OwnedFd, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fd.try_clone()?.into_inner()?;
    let mut buffer = vec![0; len as usize];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_write(path: &str, data: &[u8]) -> io::Result<u64> {
    fs::write(path, data)?;
    Ok(data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> io::Result<u64> {
    fs::write(path, &data[..len as usize])?;
    Ok(len)
}

pub fn fs_fwrite(fd: &fd::OwnedFd, data: &[u8]) -> io::Result<u64> {
    let mut file = fd.try_clone()?.into_inner()?;
    file.write_all(data)?;
    Ok(data.len() as u64)
}

pub fn fs_fnwrite(fd: &fd::OwnedFd, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = fd.try_clone()?.into_inner()?;
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_mkdir(path: &str, mode: u32) -> io::Result<()> {
    fs::create_dir(path)?;
    Ok(())
}

pub fn fs_rmdir(path: &str) -> io::Result<()> {
    fs::remove_dir(path)
}

pub fn fs_exists(path: &str) -> bool {
    fs::metadata(path).is_ok()
}
```