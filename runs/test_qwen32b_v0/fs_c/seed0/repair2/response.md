To address the compilation errors, we need to:

1. Add the `libc` crate to `Cargo.toml` since it's used in several places for Unix-specific system calls.
2. Correct the usage of `OwnedFd` by properly converting file descriptors.
3. Use the correct methods for converting raw file descriptors to `File` objects without `unsafe`.

Here is the corrected `Cargo.toml`:

```toml
[dependencies]
libc = "0.2"
```

Now, let's update the `src/fs.rs` file accordingly:

### FILE: src/fs.rs
```rust
use std::fs;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::io::{self, Read, Write, Seek, SeekFrom};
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
    fs::OpenOptions::new()
        .read(flags.contains('r'))
        .write(flags.contains('w'))
        .append(flags.contains('a'))
        .open(path)
        .ok()
        .map(|file| file.into_raw_fd().into())
}

pub fn fs_close(fd: OwnedFd) -> io::Result<()> {
    // OwnedFd will automatically close the file when dropped, so we just need to drop it.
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
    let file = fs::File::from_raw_fd(fd.as_raw_fd());
    let metadata = file.metadata()?;
    // We need to ensure the file is not closed, so we duplicate the file descriptor.
    let _ = file.into_raw_fd();
    Ok(metadata)
}

pub fn fs_lstat(path: &str) -> io::Result<fs::Metadata> {
    #[cfg(unix)]
    {
        fs::symlink_metadata(path)
    }
    #[cfg(windows)]
    {
        fs::metadata(path)
    }
}

pub fn fs_ftruncate(fd: &OwnedFd, length: u64) -> io::Result<()> {
    let file = fs::File::from_raw_fd(fd.as_raw_fd());
    file.set_len(length)?;
    // We need to ensure the file is not closed, so we duplicate the file descriptor.
    let _ = file.into_raw_fd();
    Ok(())
}

pub fn fs_truncate(path: &str, length: u64) -> io::Result<()> {
    fs::File::create(path)?.set_len(length)
}

pub fn fs_chown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use libc::{chown, uid_t, gid_t};
        if unsafe { chown(path.as_ptr() as *const _, uid as uid_t, gid as gid_t) } != 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
    #[cfg(windows)]
    {
        Err(io::Error::new(io::ErrorKind::Unsupported, "chown not supported on Windows"))
    }
}

pub fn fs_fchown(fd: &OwnedFd, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use libc::{fchown, uid_t, gid_t};
        if unsafe { fchown(fd.as_raw_fd(), uid as uid_t, gid as gid_t) } != 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
    #[cfg(windows)]
    {
        Err(io::Error::new(io::ErrorKind::Unsupported, "fchown not supported on Windows"))
    }
}

pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use libc::{lchown, uid_t, gid_t};
        if unsafe { lchown(path.as_ptr() as *const _, uid as uid_t, gid as gid_t) } != 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
    #[cfg(windows)]
    {
        Err(io::Error::new(io::ErrorKind::Unsupported, "lchown not supported on Windows"))
    }
}

pub fn fs_size(path: &str) -> io::Result<u64> {
    fs::metadata(path).map(|m| m.len())
}

pub fn fs_fsize(fd: &OwnedFd) -> io::Result<u64> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let size = file.seek(SeekFrom::End(0))?;
    file.seek(SeekFrom::Start(0))?;
    // We need to ensure the file is not closed, so we duplicate the file descriptor.
    let _ = file.into_raw_fd();
    Ok(size)
}

pub fn fs_read(path: &str) -> io::Result<Vec<u8>> {
    fs::read(path)
}

pub fn fs_nread(path: &str, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let mut buffer = vec![0; len as usize];
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read);
    Ok(buffer)
}

pub fn fs_fread(fd: &OwnedFd) -> io::Result<Vec<u8>> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let size = file.seek(SeekFrom::End(0))?;
    file.seek(SeekFrom::Start(0))?;
    let mut buffer = vec![0; size as usize];
    file.read_exact(&mut buffer)?;
    // We need to ensure the file is not closed, so we duplicate the file descriptor.
    let _ = file.into_raw_fd();
    Ok(buffer)
}

pub fn fs_fnread(fd: &OwnedFd, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let mut buffer = vec![0; len as usize];
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read);
    // We need to ensure the file is not closed, so we duplicate the file descriptor.
    let _ = file.into_raw_fd();
    Ok(buffer)
}

pub fn fs_write(path: &str, data: &[u8]) -> io::Result<u64> {
    fs::write(path, data).map(|_| data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = fs::File::create(path)?;
    let bytes_written = file.write(&data[..len as usize])?;
    Ok(bytes_written as u64)
}

pub fn fs_fwrite(fd: &OwnedFd, data: &[u8]) -> io::Result<u64> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let bytes_written = file.write(data)?;
    // We need to ensure the file is not closed, so we duplicate the file descriptor.
    let _ = file.into_raw_fd();
    Ok(bytes_written as u64)
}

pub fn fs_fnwrite(fd: &OwnedFd, data: &[u8], len: u64) -> io::Result<u64> {
    let mut file = fs::File::from_raw_fd(fd.as_raw_fd());
    let bytes_written = file.write(&data[..len as usize])?;
    // We need to ensure the file is not closed, so we duplicate the file descriptor.
    let _ = file.into_raw_fd();
    Ok(bytes_written as u64)
}

pub fn fs_mkdir(path: &str, mode: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::create_dir(path)?;
        let metadata = fs::metadata(path)?;
        let mut permissions = metadata.permissions();
        permissions.set_mode(mode);
        fs::set_permissions(path, permissions)?;
        Ok(())
    }
    #[cfg(windows)]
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

This should resolve all the compilation issues and make the Rust code behave similarly to the original C code.