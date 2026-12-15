### FILE: src/fs.rs
```rust
use std::fs;
use std::fs::File;
use std::io::{self, Read, Write, Seek, SeekFrom};
use std::os::unix::prelude::{AsRawFd, MetadataExt, OpenOptionsExt};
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
    eprintln!("fs: {}: error: {}", s, io::Error::last_os_error());
}

pub fn fs_open(path: &str, flags: &str) -> Result<File> {
    let mut options = fs::OpenOptions::new();
    match flags {
        FS_OPEN_READ => options.read(true),
        FS_OPEN_WRITE => options.write(true).create(true).truncate(true),
        FS_OPEN_READWRITE => options.read(true).write(true).create(true),
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid flags")),
    };
    options.open(path)
}

pub fn fs_close(file: File) -> Result<()> {
    drop(file);
    Ok(())
}

pub fn fs_rename(from: &str, to: &str) -> Result<()> {
    fs::rename(from, to)
}

pub fn fs_stat(path: &str) -> Result<fs::Metadata> {
    fs::metadata(path)
}

pub fn fs_fstat(file: &File) -> Result<fs::Metadata> {
    file.metadata()
}

#[cfg(not(target_os = "windows"))]
pub fn fs_lstat(path: &str) -> Result<fs::Metadata> {
    use std::os::unix::fs::MetadataExt;
    fs::symlink_metadata(path)
}

#[cfg(target_os = "windows")]
pub fn fs_lstat(path: &str) -> Result<fs::Metadata> {
    fs::metadata(path)
}

pub fn fs_ftruncate(file: &File, length: u64) -> Result<()> {
    file.set_len(length)
}

pub fn fs_truncate(path: &str, length: u64) -> Result<()> {
    fs::OpenOptions::new().write(true).open(path)?.set_len(length)
}

#[cfg(not(target_os = "windows"))]
pub fn fs_chown(path: &str, uid: u32, gid: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = fs::metadata(path)?;
    let mut permissions = metadata.permissions();
    permissions.set_mode((metadata.mode() & !0o777) | (uid << 16) | (gid << 8));
    fs::set_permissions(path, permissions)
}

#[cfg(target_os = "windows")]
pub fn fs_chown(_path: &str, _uid: u32, _gid: u32) -> Result<()> {
    Err(io::Error::new(io::ErrorKind::Other, "chown not supported on windows"))
}

#[cfg(not(target_os = "windows"))]
pub fn fs_fchown(file: &File, uid: u32, gid: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = file.metadata()?;
    let mut permissions = metadata.permissions();
    permissions.set_mode((metadata.mode() & !0o777) | (uid << 16) | (gid << 8));
    file.set_permissions(permissions)
}

#[cfg(target_os = "windows")]
pub fn fs_fchown(_file: &File, _uid: u32, _gid: u32) -> Result<()> {
    Err(io::Error::new(io::ErrorKind::Other, "fchown not supported on windows"))
}

#[cfg(not(target_os = "windows"))]
pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> Result<()> {
    nix::unistd::lchown(path, Some(nix::unistd::Uid::from_raw(uid)), Some(nix::unistd::Gid::from_raw(gid)))?;
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn fs_lchown(_path: &str, _uid: u32, _gid: u32) -> Result<()> {
    Err(io::Error::new(io::ErrorKind::Other, "lchown not supported on windows"))
}

pub fn fs_size(path: &str) -> Result<u64> {
    let metadata = fs::metadata(path)?;
    Ok(metadata.len())
}

pub fn fs_fsize(file: &File) -> Result<u64> {
    let pos = file.stream_position()?;
    file.seek(SeekFrom::End(0))?;
    let size = file.stream_position()?;
    file.seek(SeekFrom::Start(pos))?;
    Ok(size)
}

pub fn fs_read(path: &str) -> Result<Vec<u8>> {
    fs_nread(path, fs_size(path)?)
}

pub fn fs_nread(path: &str, len: u64) -> Result<Vec<u8>> {
    let mut file = fs_open(path, FS_OPEN_READ)?;
    fs_fnread(&mut file, len)
}

pub fn fs_fread(file: &File) -> Result<Vec<u8>> {
    fs_fnread(file, fs_fsize(file)?)
}

pub fn fs_fnread(file: &File, len: u64) -> Result<Vec<u8>> {
    let mut buffer = vec![0; len as usize];
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read);
    Ok(buffer)
}

pub fn fs_write(path: &str, data: &[u8]) -> Result<u64> {
    fs_nwrite(path, data, data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> Result<u64> {
    let mut file = fs_open(path, FS_OPEN_WRITE)?;
    fs_fnwrite(&mut file, data, len)
}

pub fn fs_fwrite(file: &File, data: &[u8]) -> Result<u64> {
    fs_fnwrite(file, data, data.len() as u64)
}

pub fn fs_fnwrite(file: &File, data: &[u8], len: u64) -> Result<u64> {
    let bytes_written = file.write(&data[..len as usize])?;
    Ok(bytes_written as u64)
}

pub fn fs_mkdir(path: &str, mode: u32) -> Result<()> {
    #[cfg(not(target_os = "windows"))]
    {
        fs::create_dir(path)?;
        let metadata = fs::metadata(path)?;
        let mut permissions = metadata.permissions();
        permissions.set_mode(mode);
        fs::set_permissions(path, permissions)
    }
    #[cfg(target_os = "windows")]
    {
        fs::create_dir(path)
    }
}

pub fn fs_rmdir(path: &str) -> Result<()> {
    fs::remove_dir(path)
}

pub fn fs_exists(path: &str) -> bool {
    Path::new(path).exists()
}
```

This Rust translation aims to replicate the behavior of the given C code while adhering to the constraints of using only safe Rust and the standard library. Note that some functions have platform-specific implementations, especially those related to file ownership (`chown`, `fchown`, `lchown`), which are not available on Windows. For these, the function returns an error indicating that the operation is not supported on Windows.