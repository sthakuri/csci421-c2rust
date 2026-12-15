```rust
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::prelude::*;
use std::os::windows::fs::PermissionsExt as WinPermissionsExt;
use std::os::windows::prelude::*;
use std::io::{self, Read, Write};
use std::ffi::OsStr;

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

pub fn fs_open(path: &str, flags: &str) -> Option<std::fs::File> {
    match std::fs::OpenOptions::new()
        .read(flags.contains('r'))
        .write(flags.contains('w'))
        .create_new(!flags.contains('+') && !flags.contains('a'))
        .append(flags.contains('a'))
        .open(path)
    {
        Ok(file) => Some(file),
        Err(_) => None,
    }
}

pub fn fs_close(mut file: std::fs::File) -> io::Result<()> {
    file.sync_all()?;
    drop(file);
    Ok(())
}

pub fn fs_rename(from: &str, to: &str) -> io::Result<()> {
    std::fs::rename(from, to)?;
    Ok(())
}

pub fn fs_stat(path: &str) -> io::Result<fs::Metadata> {
    fs::metadata(path)
}

pub fn fs_fstat(file: &std::fs::File) -> io::Result<fs::Metadata> {
    file.metadata()
}

pub fn fs_lstat(path: &str) -> io::Result<fs::Metadata> {
    fs::symlink_metadata(path)
}

pub fn fs_ftruncate(file: &std::fs::File, length: u64) -> io::Result<()> {
    file.set_len(length)?;
    Ok(())
}

pub fn fs_truncate(path: &str, length: u64) -> io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(false)
        .truncate(true)
        .open(path)?;
    file.set_len(length)?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn fs_chown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = fs::metadata(path)?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(permissions.mode() | (uid << 16) | gid);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn fs_fchown(file: &std::fs::File, uid: u32, gid: u32) -> io::Result<()> {
    let metadata = file.metadata()?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(permissions.mode() | (uid << 16) | gid);
    file.set_permissions(&permissions)?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = fs::symlink_metadata(path)?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(permissions.mode() | (uid << 16) | gid);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn fs_chown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    use std::os::windows::fs::PermissionsExt;
    let metadata = fs::metadata(path)?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(permissions.mode() | (uid << 16) | gid);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn fs_fchown(file: &std::fs::File, uid: u32, gid: u32) -> io::Result<()> {
    let metadata = file.metadata()?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(permissions.mode() | (uid << 16) | gid);
    file.set_permissions(&permissions)?;
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    use std::os::windows::fs::PermissionsExt;
    let metadata = fs::symlink_metadata(path)?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(permissions.mode() | (uid << 16) | gid);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

pub fn fs_size(path: &str) -> io::Result<u64> {
    let metadata = fs::metadata(path)?;
    Ok(metadata.len())
}

pub fn fs_fsize(file: &std::fs::File) -> io::Result<u64> {
    let metadata = file.metadata()?;
    Ok(metadata.len())
}

pub fn fs_read(path: &str) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents)?;
    Ok(contents)
}

pub fn fs_nread(path: &str, len: usize) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut contents = vec![0; len];
    file.read_exact(&mut contents)?;
    Ok(contents)
}

pub fn fs_fread(file: &std::fs::File) -> io::Result<Vec<u8>> {
    let metadata = file.metadata()?;
    let mut contents = vec![0; metadata.len() as usize];
    file.read_exact(&mut contents)?;
    Ok(contents)
}

pub fn fs_fnread(file: &std::fs::File, len: usize) -> io::Result<Vec<u8>> {
    let mut contents = vec![0; len];
    file.read_exact(&mut contents)?;
    Ok(contents)
}

pub fn fs_write(path: &str, data: &[u8]) -> io::Result<usize> {
    let mut file = fs::File::create(path)?;
    file.write_all(data)?;
    Ok(data.len())
}

pub fn fs_nwrite(path: &str, data: &[u8], len: usize) -> io::Result<usize> {
    let mut file = fs::File::create(path)?;
    file.write_all(&data[..len])?;
    Ok(len)
}

pub fn fs_fwrite(file: &std::fs::File, data: &[u8]) -> io::Result<usize> {
    file.write_all(data)?;
    Ok(data.len())
}

pub fn fs_fnwrite(file: &std::fs::File, data: &[u8], len: usize) -> io::Result<usize> {
    file.write_all(&data[..len])?;
    Ok(len)
}

pub fn fs_mkdir(path: &str, mode: u32) -> io::Result<()> {
    fs::create_dir_with_mode(path, mode)?;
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