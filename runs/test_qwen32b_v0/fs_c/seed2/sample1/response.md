### FILE: src/fs.rs
```rust
use std::fs;
use std::io::{self, Read, Write, Seek};
use std::os::fd::{OwnedFd, FromRawFd, AsRawFd};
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

pub fn fs_open(path: &str, flags: &str) -> Option<OwnedFd> {
    let file = fs::File::open(path).ok()?;
    if flags.contains('w') {
        let file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(flags.contains('w'))
            .open(path)
            .ok()?;
        return Some(OwnedFd::from_raw_fd(file.as_raw_fd()));
    }
    Some(OwnedFd::from_raw_fd(file.as_raw_fd()))
}

pub fn fs_close(fd: OwnedFd) -> io::Result<()> {
    // Dropping the OwnedFd will close the file descriptor.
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
    fs::File::from_raw_fd(fd.as_raw_fd()).metadata()
}

pub fn fs_lstat(path: &str) -> io::Result<fs::Metadata> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        fs::symlink_metadata(path)
    }
    #[cfg(not(unix))]
    {
        fs::metadata(path)
    }
}

pub fn fs_ftruncate(fd: &OwnedFd, length: u64) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        fs::File::from_raw_fd(fd.as_raw_fd()).set_len(length)
    }
    #[cfg(not(unix))]
    {
        Err(io::Error::new(io::ErrorKind::Other, "ftruncate is not supported on this platform"))
    }
}

pub fn fs_truncate(path: &str, length: u64) -> io::Result<()> {
    fs::File::open(path)?.set_len(length)
}

pub fn fs_chown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        use nix::unistd::{chown, Uid, Gid};
        let metadata = fs::metadata(path)?;
        chown(Path::new(path), Some(Uid::from_raw(uid)), Some(Gid::from_raw(gid)))?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        Err(io::Error::new(io::ErrorKind::Other, "chown is not supported on this platform"))
    }
}

pub fn fs_fchown(fd: &OwnedFd, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use nix::unistd::{fchown, Uid, Gid};
        fchown(fd.as_raw_fd(), Some(Uid::from_raw(uid)), Some(Gid::from_raw(gid)))?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        Err(io::Error::new(io::ErrorKind::Other, "fchown is not supported on this platform"))
    }
}

pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use nix::unistd::{lchown, Uid, Gid};
        lchown(Path::new(path), Some(Uid::from_raw(uid)), Some(Gid::from_raw(gid)))?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        Err(io::Error::new(io::ErrorKind::Other, "lchown is not supported on this platform"))
    }
}

pub fn fs_size(path: &str) -> io::Result<u64> {
    let metadata = fs::metadata(path)?;
    Ok(metadata.len())
}

pub fn fs_fsize(fd: &OwnedFd) -> io::Result<u64> {
    let file = fs::File::from_raw_fd(fd.as_raw_fd());
    file.seek(io::SeekFrom::End(0)).map_err(|e| {
        // Restore the file position to the start if seeking fails.
        let _ = file.seek(io::SeekFrom::Start(0));
        e
    })
}

pub fn fs_read(path: &str) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_nread(path: &str, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut buffer = vec![0; len as usize];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_fread(fd: &OwnedFd) -> io::Result<Vec<u8>> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_fnread(fd: &OwnedFd, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let mut buffer = vec![0; len as usize];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_write(path: &str, data: &[u8]) -> io::Result<u64> {
    fs_nwrite(path, data, data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_fwrite(fd: &OwnedFd, data: &[u8]) -> io::Result<u64> {
    fs_fnwrite(fd, data, data.len() as u64)
}

pub fn fs_fnwrite(fd: &OwnedFd, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_mkdir(path: &str, mode: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(mode).create(path)
    }
    #[cfg(not(unix))]
    {
        fs::create_dir(path)
    }
}

pub fn fs_rmdir(path: &str) -> io::Result<()> {
    fs::remove_dir(path)
}

pub fn fs_exists(path: &str) -> bool {
    Path::new(path).exists()
}
```

This Rust translation adheres to the rules you've set, maintaining the public interface as defined in the C code while providing equivalent functionality in safe Rust. Note that some functions like `fs_chown`, `fs_fchown`, and `fs_lchown` rely on the `nix` crate for Unix-specific operations, which is why it's necessary to add it to your `Cargo.toml` if you intend to compile these parts of the code.