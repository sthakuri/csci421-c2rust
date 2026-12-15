### FILE: src/fs.rs

```rust
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::prelude::*;
use std::io::{self, Read, Write};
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

pub fn fs_error(s: &str) {
    eprintln!("fs: {}: error", s);
}

pub fn fs_open(path: &str, flags: &str) -> Option<File> {
    File::open(path).ok()
}

pub fn fs_close(mut file: File) -> io::Result<()> {
    file.close()
}

pub fn fs_rename(from: &str, to: &str) -> io::Result<()> {
    std::fs::rename(from, to)
}

pub fn fs_stat(path: &str) -> io::Result<std::fs::Metadata> {
    fs::metadata(path)
}

pub fn fs_fstat(file: &File) -> io::Result<std::fs::Metadata> {
    file.metadata()
}

pub fn fs_lstat(path: &str) -> io::Result<std::fs::Metadata> {
    fs::symlink_metadata(path)
}

pub fn fs_ftruncate(file: &File, length: u64) -> io::Result<()> {
    file.set_len(length)
}

pub fn fs_truncate(path: &str, length: u64) -> io::Result<()> {
    fs::set_file_permissions(Path::new(path), PermissionsExt::from_mode((length << 64) as u32))
}

pub fn fs_chown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(not(target_os = "linux"))]
    return Err(io::Error::new(io::ErrorKind::Other, "Unsupported on this platform"));

    use libc::{chown, c_int};

    let res = unsafe { chown(path.as_ptr() as _, uid as c_int, gid as c_int) };
    if res == -1 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub fn fs_fchown(file: &File, uid: u32, gid: u32) -> io::Result<()> {
    fs_chown(file.path().to_str().unwrap(), uid, gid)
}

pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    fs_chown(path, uid, gid)
}

pub fn fs_size(path: &str) -> io::Result<u64> {
    let metadata = fs_stat(path)?;
    Ok(metadata.len())
}

pub fn fs_fsize(file: &File) -> io::Result<u64> {
    let metadata = file.metadata()?;
    Ok(metadata.len())
}

pub fn fs_read(path: &str) -> io::Result<Vec<u8>> {
    let mut file = fs_open(path, FS_OPEN_READ)?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents)?;
    Ok(contents)
}

pub fn fs_nread(path: &str, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fs_open(path, FS_OPEN_READ)?;
    let mut contents = vec![0; len as usize];
    file.read_exact(&mut contents)?;
    Ok(contents)
}

pub fn fs_fread(file: &File) -> io::Result<Vec<u8>> {
    fs_nread(file.path().to_str().unwrap(), fs_fsize(file)?)
}

pub fn fs_fnread(file: &File, len: u64) -> io::Result<Vec<u8>> {
    let mut contents = vec![0; len as usize];
    file.read_exact(&mut contents)?;
    Ok(contents)
}

pub fn fs_write(path: &str, data: &[u8]) -> io::Result<u64> {
    fs_nwrite(path, data, data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = fs_open(path, FS_OPEN_WRITE)?;
    file.write_all(data)?;
    Ok(len)
}

pub fn fs_fwrite(file: &File, data: &[u8]) -> io::Result<u64> {
    fs_nwrite(file.path().to_str().unwrap(), data, data.len() as u64)
}

pub fn fs_fnwrite(file: &File, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = fs_open(file.path().to_str().unwrap(), FS_OPEN_WRITE)?;
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_mkdir(path: &str, mode: u32) -> io::Result<()> {
    fs::create_dir_with(path, mode)
}

pub fn fs_rmdir(path: &str) -> io::Result<()> {
    fs::remove_dir(path)
}

pub fn fs_exists(path: &str) -> bool {
    fs::metadata(path).is_ok()
}
```