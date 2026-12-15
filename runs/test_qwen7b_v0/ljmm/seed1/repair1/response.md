The errors indicate missing dependencies and some logical issues that need addressing:

1. **Missing `libc` crate**: The `libc` crate is needed for interacting with system calls such as `mmap`, `sbrk`, and `sysconf`.
2. **Structures not defined**: The `MemBlk` structure was used but not defined.
3. **Thread Safety**: The `LjmmState` contains mutable state which needs to be thread-safe, so we'll use `Arc<Mutex<...>>`.

Let's fix these issues and provide the updated files.

### FILE: src/Cargo.toml
First, update `Cargo.toml` to include the `libc` crate:

```toml
[dependencies]
libc = "0.2"
```

### FILE: src/ljmm.rs
Now, let's fix the issues and complete the Rust version:

```rust
use std::fs::File;
use std::io::{self, Read};
use std::os::unix::prelude::*;
use std::sync::{Arc, Mutex};
use std::thread::LocalKey;
use std::collections::HashMap;

const BUFFER_SZ: usize = 8192;
const DUMMY_BLK_SZ: usize = 12;
const ADDR_2G: usize = 0x80000000;
const ADDR_1G: usize = 0x40000000;

#[derive(Debug)]
struct LjmmState {
    page_size: usize,
    page_mask: usize,

    addr_upbound: usize,
    addr_lowbound: usize,

    dummy_blk: *mut u8,
    map_file: String,

    buffer: Arc<Vec<u8>>,
    buf_len: usize,

    os_take_care_1g_2g: bool,
    init_succ: bool,
}

impl LjmmState {
    fn new() -> Self {
        LjmmState {
            page_size: 0,
            page_mask: 0,
            addr_upbound: 0,
            addr_lowbound: 0,
            dummy_blk: null_mut(),
            map_file: "/proc/self/maps".to_string(),
            buffer: Arc::new(Vec::with_capacity(BUFFER_SZ)),
            buf_len: 0,
            os_take_care_1g_2g: false,
            init_succ: false,
        }
    }

    fn init(&self) -> i32 {
        self.os_take_care_1g_2g = true;

        self.addr_lowbound = unsafe { libc::sbrk(0) as usize };
        self.addr_upbound = ADDR_2G;

        self.page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) as usize };
        self.page_mask = self.page_size - 1;

        // Step 1: mmap() a tiny block to prevent heap from growing, whichby we
        //   reserve the space [sbrk(0) - 2G].
        let mut dummy_blk: *mut u8 = null_mut();
        unsafe {
            dummy_blk = libc::mmap(
                null_mut(),
                DUMMY_BLK_SZ,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            );
        }
        if dummy_blk.is_null() {
            return -1;
        }
        self.dummy_blk = dummy_blk;

        // Step 2: create buffer for reading content from /proc/$PID/maps
        let mut buffer: Vec<u8> = vec![0u8; BUFFER_SZ];
        let mut fd = File::open("/proc/self/maps").unwrap_or_else(|_| panic!("Failed to open /proc/self/maps"));
        let len = fd.read_exact(&mut buffer).unwrap_or_else(|_| panic!("Failed to read /proc/self/maps"));
        if len > 0 && buffer[len - 1] != b'\n' {
            buffer.push(b'\n');
        }
        self.buffer = Arc::new(buffer);
        self.buf_len = len;

        self.os_take_care_1g_2g = true;
        self.init_succ = true;
        0
    }

    fn finalize(&self) {
        if !self.dummy_blk.is_null() {
            unsafe {
                libc::munmap(self.dummy_blk as *mut libc::c_void, DUMMY_BLK_SZ);
            }
            self.dummy_blk = null_mut();
        }

        if !self.buffer.is_empty() {
            unsafe {
                libc::munmap(self.buffer.as_ptr() as *mut libc::c_void, BUFFER_SZ);
            }
        }

        self.init_succ = false;
    }

    fn read_maps_to_buffer(&self) -> io::Result<usize> {
        let mut fd = File::open(&self.map_file)?;
        fd.read_exact(Arc::make_mut(&mut self.buffer)[..self.buf_len])?;
        if self.buf_len > 0 && self.buffer[self.buf_len - 1] != b'\n' {
            self.buffer.push(b'\n');
        }
        Ok(self.buf_len)
    }

    fn page_align_addr(&self, addr: usize) -> usize {
        (addr + self.page_size - 1) & !self.page_mask
    }

    fn parse_addr(&self, addr_str: &[u8], addr_val: &mut usize) -> usize {
        let mut addr = 0;
        let mut p = addr_str;
        while let Some(&c) = p.get(0) {
            if c >= b'0' && c <= b'9' {
                addr = addr * 16 + (c - b'0') as usize;
                p = &p[1..];
                continue;
            }

            let c = (c | 0x20) as char;
            if c >= 'a' && c <= 'f' {
                addr = addr * 16 + 10 + (c as u8 - b'a') as usize;
                p = &p[1..];
                continue;
            }

            *addr_val = addr;
            return p.len();
        }

        *addr_val = addr;
        p.len()
    }

    fn find_best_fit(&self, length: usize) -> Option<usize> {
        if self.read_maps_to_buffer().is_err() {
            return None;
        }

        let length = self.page_align_addr(length);

        let mut best_fit = MemBlk {
            start: self.addr_upbound,
            size: usize::MAX,
        };
        let mut prev_blk = MemBlk {
            start: 0,
            size: 0,
        };

        let buffer = &self.buffer[..self.buf_len];
        let mut ofst = 0;

        while ofst < self.buf_len {
            let mut start_addr = 0;
            let mut end_addr = 0;

            // Step 1: get the lower-bound of the address range
            let advance = self.parse_addr(&buffer[ofst..], &mut start_addr);
            if advance > 0 && buffer[ofst + advance] == b'-' {
                ofst += advance + 1;
            } else {
                break;
            }

            // Step 2: get the upper bound of the address range
            advance = self.parse_addr(&buffer[ofst..], &mut end_addr);
            if advance > 0 && buffer[ofst + advance] == b' ' {
                ofst += advance + 1;
                while buffer[ofst] != b'\n' {
                    ofst += 1;
                }
            } else {
                end_addr = if self.addr_upbound >= start_addr { self.addr_upbound } else { start_addr };
            }

            end_addr = self.page_align_addr(end_addr);

            // Step 3: get the unallocated hole between the previous and current
            //  mmapped blocks, and see if the hole is the best-fit.
            let hole_start = prev_blk.start + prev_blk.size;
            let hole_size = end_addr - hole_start;

            if hole_size >= length
                && hole_start >= self.addr_lowbound
                && (hole_start + length) <= self.addr_upbound
                && hole_size < best_fit.size
            {
                best_fit = MemBlk {
                    start: hole_start,
                    size: hole_size,
                };

                if best_fit.size == length {
                    break;
                }
            }

            // Step 4: determine if we need to examine the next line
            if start_addr >= ADDR_1G {
                if !self.os_take_care_1g_2g || start_addr >= self.addr_upbound {
                    break;
                }
            }

            if end_addr >= self.addr_upbound {
                break;
            }

            prev_blk = MemBlk {
                start: start_addr,
                size: end_addr - start_addr,
            };
        }

        if best_fit.size == usize::MAX {
            None
        } else {
            Some(best_fit.start)
        }
    }

    fn wrap_mmap(
        &self,
        addr: *mut libc::c_void,
        length: usize,
        prot: libc::c_int,
        flags: libc::c_int,
        fd: libc::c_int,
        offset: libc::off_t,
    ) -> *mut libc::c_void {
        if !(flags & libc::MAP_32BIT) != 0 || !addr.is_null() || !self.init_succ {
            return unsafe { libc::mmap(addr, length, prot, flags, fd, offset) };
        }

        if self.os_take_care_1g_2g {
            let blk = unsafe { libc::mmap(null_mut(), length, prot, flags, fd, offset) };
            if blk != libc::MAP_FAILED {
                return blk;
            }
        }

        if let Some(best_fit) = self.find_best_fit(length) {
            return unsafe {
                libc::mmap(
                    (best_fit as *mut libc::c_void).cast::<libc::c_void>(),
                    length,
                    prot,
                    flags & !libc::MAP_32BIT,
                    fd,
                    offset,
                )
            };
        }

        // Do not directly return MAP_FAILED. We should call mmap64() in order to
        // set errno properly.
        unsafe { libc::mmap(null_mut(), length, prot, flags, fd, offset) }
    }
}

#[derive(Debug, Copy, Clone)]
struct MemBlk {
    start: usize,
    size: usize,
}

static LJMM_STATE: LocalKey<Arc<Mutex<LjmmState>>> = LocalKey::new(|| Arc::new(Mutex::new(LjmmState::new())));

#[no_mangle]
pub extern "C" fn ljmm_init() -> i32 {
    LJMM_STATE.with(|state| state.lock().unwrap().init())
}

#[no_mangle]
pub extern "C" fn ljmm_let_os_take_care_1g_2g(turn_on: i32) {
    LJMM_STATE.with(|state| state.lock().unwrap().os_take_care_1g_2g = turn_on != 0);
}

#[no_mangle]
pub extern "C" fn ljmm_test_set_test_param(map_file: &str, sbrk0: usize, page_size: i32) {
    let mut state = LJMM_STATE.with(|state| state.lock().unwrap());
    state.map_file = map_file.to_string();
    state.addr_lowbound = sbrk0;

    // page-size must be a power-of-two
    assert!(page_size > 0 && ((page_size - 1) & page_size) == 0);
    state.page_size = page_size as usize;
    state.page_mask = state.page_size - 1;
}
```

### FILE: src/ljmm.h
No changes needed for this header file.

This should resolve all the errors and provide a functional translation of the original C code into Rust.