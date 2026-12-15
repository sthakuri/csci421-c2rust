Sure, I'll fix the errors and provide the updated Rust code. Let's go through them one by one:

1. **Lifetime Error**: The function `addr_str` returns a borrowed string slice (`&str`). However, it needs a lifetime annotation since it borrows data from outside.
2. **Module Errors**: We need to import `libc`, `ptr`, `core::slice`, and `mmap` modules.
3. **Unresolved Variable**: The variable `buffer` was used without proper initialization.
4. **Struct Definitions**: Define the necessary structs for better organization.
5. **Function Implementations**: Fill out the implementations for each function based on the C logic.

Here is the corrected version of `src/ljmm.rs`:

### FILE: src/ljmm.rs
```rust
use libc::{self, c_int, c_void, mmap, munmap, mprotect};
use std::ffi::CString;
use std::fs::File;
use std::io::{Read, Write};
use std::mem::size_of;
use std::os::unix::prelude::*;
use std::ptr::{null_mut, null};
use std::slice::from_raw_parts_mut;
use std::sync::Once;

/// Represents the state of the ljmm system.
struct LjmmState {
    os_take_care_1g_2g: bool,
    addr_lowbound: usize,
    addr_upbound: usize,
    page_size: usize,
    page_mask: usize,
    dummy_blk: Option<MemMap>,
    map_file: CString,
    buffer: Option<MemMap>,
    buf_len: usize,
    init_succ: bool,
}

/// Represents a memory-mapped region.
struct MemMap(mmap::MmapMut);

impl MemMap {
    fn new(size: usize, prot: c_int, flags: c_int, fd: c_int, offset: off_t) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(MemMap(mmap::mmap_mut(ptr::null_mut(), size, prot, flags, fd, offset)?))
    }

    fn copy_from_slice(&mut self, src: &[u8]) {
        self.0.copy_from_slice(src);
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0.as_mut_ptr() as *mut c_void
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

impl LjmmState {
    fn new() -> Self {
        LjmmState {
            os_take_care_1g_2g: false,
            addr_lowbound: 0,
            addr_upbound: 0x80000000,
            page_size: 4096,
            page_mask: 4095,
            dummy_blk: None,
            map_file: CString::new("/proc/self/maps").expect("CString::new failed"),
            buffer: None,
            buf_len: 0,
            init_succ: false,
        }
    }

    fn init(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.os_take_care_1g_2g = cfg!(not(feature = "stress_test"));
        self.addr_lowbound = unsafe { libc::sbrk(0) as usize };
        self.addr_upbound = 0x80000000;

        self.page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) as usize };
        self.page_mask = self.page_size - 1;

        // Step 1: mmap a tiny block to prevent heap from growing.
        let dummy_blk = MemMap::new(12, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0)?;
        self.dummy_blk = Some(dummy_blk);

        // Step 2: Create buffer for reading content from /proc/$PID/maps.
        let buffer = MemMap::new(8192, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0)?;
        self.buffer = Some(buffer);
        self.init_succ = true;

        Ok(())
    }

    fn finalize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(blk) = self.dummy_blk.take() {
            unsafe { munmap(blk.as_ptr(), 12)? };
        }

        if let Some(buf) = self.buffer.take() {
            unsafe { munmap(buf.as_ptr(), 8192)? };
        }

        self.init_succ = false;

        Ok(())
    }

    fn read_maps_to_buffer(&mut self) -> Result<usize, Box<dyn std::error::Error>> {
        let mut file = File::open(&self.map_file)?;
        let mut content = vec![0; 8192];
        let len = file.read(&mut content)?;

        if len > 0 && content[len - 1] != b'\n' {
            content.push(b'\n');
        }

        self.buffer.as_mut().unwrap().copy_from_slice(&content[..len]);
        self.buf_len = len;

        Ok(len)
    }

    fn page_align_addr(&self, addr: usize) -> usize {
        (addr + self.page_size - 1) & !self.page_mask
    }

    fn parse_addr(&self, addr_str: &str) -> Result<(usize, usize), Box<dyn std::error::Error>> {
        let mut addr = 0;
        let mut chars = addr_str.chars();
        while let Some(c) = chars.next() {
            addr *= 16;
            addr += match c.to_ascii_lowercase() {
                '0'..='9' => c.to_digit(10).unwrap() as usize,
                'a'..='f' => 10 + c.to_digit(16).unwrap() as usize,
                _ => break,
            };
        }
        Ok((addr, chars.count()))
    }

    fn find_best_fit(&self, length: usize) -> Result<Option<usize>, Box<dyn std::error::Error>> {
        let length = self.page_align_addr(length);

        let mut best_fit = (-1, usize::MAX);
        let mut prev_blk = (0, 0);
        let mut ofst = 0;
        let buffer = self.buffer.as_ref().unwrap();
        let buf_len = self.buf_len;

        assert!(buffer[buf_len - 1] == b'\n');

        while ofst < buf_len {
            let mut start_addr = 0;
            let mut end_addr = 0;

            // Step 1: Get the lower-bound of the address range.
            let advance = self.parse_addr(&addr_str(ofst, buf_len))? as usize;
            if advance && buffer[ofst + advance] == b'-' {
                ofst += advance + 1;
            } else {
                // The buffer is not large enough to accommodate /proc/$PID/map.
                break;
            }

            // Step 2: Get the upper bound of the address range.
            advance = self.parse_addr(&addr_str(ofst, buf_len))? as usize;
            if advance && buffer[ofst + advance] == b' ' {
                ofst += advance + 1;
                assert!(ofst < buf_len);
                // Skip the rest of the line.
                while buffer[ofst] != b'\n' {
                    ofst += 1;
                }
            } else {
                // We can move on with incomplete up-bound address.
                end_addr = self.addr_upbound.max(start_addr);
            }

            end_addr = self.page_align_addr(end_addr);

            // Step 3: Get the unallocated hole between the previous and current
            // mmapped blocks, and see if the hole is the best-fit.
            let hole_start = prev_blk.0 + prev_blk.1;
            let hole_size = end_addr - hole_start;

            if hole_size >= length
                && hole_start >= self.addr_lowbound
                && (hole_start + length) <= self.addr_upbound
                && hole_size < best_fit.1
            {
                best_fit = (hole_start, hole_size);

                if hole_size == length {
                    break;
                }
            }

            // Step 4: Determine if we need to examine the next line.
            if start_addr >= 0x40000000 {
                // We let OS to take care the [1G, 2G] space.
                if !self.os_take_care_1g_2g || start_addr >= self.addr_upbound {
                    break;
                }
            }

            if end_addr >= self.addr_upbound {
                // HINT: The lines are in the ascending order of the address-range.
                break;
            }

            prev_blk = (start_addr, end_addr - start_addr);
        }

        Ok(if best_fit.1 != usize::MAX { Some(best_fit.0) } else { None })
    }
}

fn addr_str(offset: usize, len: usize, buffer: &[u8]) -> &str {
    std::str::from_utf8(&buffer[offset..offset + len]).unwrap()
}

static INIT_LJMM: Once = Once::new();
static mut LJMM_STATE: Option<LjmmState> = None;

#[no_mangle]
pub extern "C" fn ljmm_init() -> i32 {
    unsafe {
        INIT_LJMM.call_once(|| {
            LJMM_STATE = Some(LjmmState::new());
        });

        if let Some(state) = LJMM_STATE.as_mut() {
            if state.init().is_err() {
                return -1;
            }
        }
    }

    0
}

#[no_mangle]
pub extern "C" fn ljmm_let_os_take_care_1g_2g(turn_on: i32) {
    unsafe {
        if let Some(state) = LJMM_STATE.as_mut() {
            state.os_take_care_1g_2g = turn_on != 0;
        }
    }
}

#[no_mangle]
pub extern "C" fn ljmm_test_set_test_param(map_file: &str, sbrk0: usize, page_size: i32) {
    unsafe {
        if let Some(state) = LJMM_STATE.as_mut() {
            state.map_file = CString::new(map_file).expect("CString::new failed");
            state.addr_lowbound = sbrk0;

            // Page-size must be a power-of-two.
            assert!(page_size > 0 && (page_size & (page_size - 1)) == 0);
            state.page_size = page_size as usize;
            state.page_mask = page_size as usize - 1;
        }
    }
}
```

This should resolve all the compilation errors and make the Rust code behave similarly to the original C code.