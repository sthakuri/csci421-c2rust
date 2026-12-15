### FILE: src/fs.rs
```rust
use std::fs;
use std::os::fd::{AsRawFd, OwnedFd};
use std::io::{self, Read, Write, Seek, SeekFrom};
use std::ffi::CString;
use std::mem;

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

pub fn fs_error(s: &str) {
    eprintln!("fs: {}: error: {}", s, io::Error::last_os_error());
}

pub fn fs_open(path: &str, flags: &str) -> Option<OwnedFd> {
    let c_path = CString::new(path).ok()?;
    let c_flags = CString::new(flags).ok()?;
    unsafe {
        let fd = libc::fopen(c_path.as_ptr(), c_flags.as_ptr());
        if fd.is_null() {
            None
        } else {
            Some(OwnedFd::from_raw_fd(fd as i32))
        }
    }
}

pub fn fs_close(fd: OwnedFd) -> io::Result<()> {
    unsafe {
        if libc::fclose(fd.into_raw_fd() as *mut libc::FILE) != 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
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
    #[cfg(target_os = "windows")]
    {
        fs::metadata(path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        use std::os::unix::fs::MetadataExt;
        let c_path = CString::new(path)?;
        unsafe {
            let mut stat = mem::zeroed();
            if libc::lstat(c_path.as_ptr(), &mut stat) == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(fs::Metadata::from(stat))
        }
    }
}

pub fn fs_ftruncate(fd: &OwnedFd, length: u64) -> io::Result<()> {
    unsafe {
        if libc::ftruncate(fd.as_raw_fd(), length as libc::off_t) == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

pub fn fs_truncate(path: &str, length: u64) -> io::Result<()> {
    fs::File::create(path)?.set_len(length)
}

pub fn fs_chown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Err(io::Error::new(io::ErrorKind::Other, "Not supported on Windows"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if unsafe { chown(path, uid as libc::uid_t, gid as libc::gid_t) } == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

pub fn fs_fchown(fd: &OwnedFd, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Err(io::Error::new(io::ErrorKind::Other, "Not supported on Windows"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if unsafe { fchown(fd.as_raw_fd(), uid as libc::uid_t, gid as libc::gid_t) } == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

pub fn fs_lchown(path: &str, uid: u32, gid: u32) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Err(io::Error::new(io::ErrorKind::Other, "Not supported on Windows"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let c_path = CString::new(path)?;
        unsafe {
            if lchown(c_path.as_ptr(), uid as libc::uid_t, gid as libc::gid_t) == -1 {
                Err(io::Error::last_os_error())
            } else {
                Ok(())
            }
        }
    }
}

pub fn fs_size(path: &str) -> io::Result<u64> {
    fs::metadata(path).map(|meta| meta.len())
}

pub fn fs_fsize(fd: &OwnedFd) -> io::Result<u64> {
    let mut file = fs::File::from(fd.try_clone()?);
    let current_pos = file.stream_position()?;
    file.seek(SeekFrom::End(0))?;
    let end_pos = file.stream_position()?;
    file.seek(SeekFrom::Start(current_pos))?;
    Ok(end_pos)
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
    let size = fs_fsize(fd)?;
    fs_fnread(fd, size)
}

pub fn fs_fnread(fd: &OwnedFd, len: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::from(fd.try_clone()?);
    let mut buffer = vec![0; len as usize];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

pub fn fs_write(path: &str, data: &[u8]) -> io::Result<u64> {
    fs::write(path, data)?;
    Ok(data.len() as u64)
}

pub fn fs_nwrite(path: &str, data: &[u8], len: u64) -> io::Result<u64> {
    let len = len.min(data.len() as u64);
    fs::write(path, &data[..len as usize])?;
    Ok(len)
}

pub fn fs_fwrite(fd: &OwnedFd, data: &[u8]) -> io::Result<u64> {
    fs_fnwrite(fd, data, data.len() as u64)
}

pub fn fs_fnwrite(fd: &OwnedFd, data: &[u8], len: u64) -> io::Result<u64> {
    let len = len.min(data.len() as u64);
    let mut file = fs::File::from(fd.try_clone()?);
    file.write_all(&data[..len as usize])?;
    Ok(len)
}

pub fn fs_mkdir(path: &str, mode: u32) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        fs::create_dir(path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        fs::create_dir(path)?;
        #[cfg(target_family = "unix")]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perm = fs::metadata(path)?.permissions();
            perm.set_mode(mode);
            fs::set_permissions(path, perm)?;
        }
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

This translation maintains the public API as specified while implementing the functionality in a safe manner using Rust's standard library. It handles platform-specific differences where necessary, such as file permissions and system calls.