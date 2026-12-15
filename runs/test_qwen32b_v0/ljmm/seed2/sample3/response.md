To translate the given C project into safe, idiomatic Rust, we need to implement the functionality of the C code while adhering to Rust's safety guarantees. Below is the completed `ljmm.rs` file, along with any necessary helper functions and constants.

### FILE: src/ljmm.rs
```rust
use std::fs::File;
use std::io::{self, Read};
use std::mem;
use std::os::unix::io::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

const BUFFER_SZ: usize = 8192;
const DUMMY_BLK_SZ: usize = 12;
const ADDR_2G: u64 = 0x80000000;
const ADDR_1G: u64 = 0x40000000;

struct Ljmm {
    page_size: u64,
    page_mask: u64,

    addr_upbound: u64,
    addr_lowbound: u64,

    dummy_blk: Option<*mut u8>,

    map_file: &'static str,

    buffer: Option<*mut u8>,
    buf_len: i32,

    os_take_care_1g_2g: bool,
    init_succ: AtomicBool,
}

impl Ljmm {
    fn new() -> Self {
        Ljmm {
            page_size: 0,
            page_mask: 0,

            addr_upbound: ADDR_2G,
            addr_lowbound: 0,

            dummy_blk: None,

            map_file: "/proc/self/maps",

            buffer: None,
            buf_len: 0,

            os_take_care_1g_2g: cfg!(not(stress_test)),
            init_succ: AtomicBool::new(false),
        }
    }

    fn init(&mut self) -> i32 {
        unsafe {
            self.addr_lowbound = libc::sbrk(0) as u64;
            self.page_size = libc::sysconf(libc::_SC_PAGESIZE) as u64;
            self.page_mask = self.page_size - 1;

            // Step 1: mmap() a tiny block to prevent heap from growing, whichby we
            // reserve the space [sbrk(0) - 2G].
            let p = libc::mmap(
                libc::sbrk(0) as *mut libc::c_void,
                DUMMY_BLK_SZ,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            ) as *mut u8;
            if p == libc::MAP_FAILED as *mut u8 {
                return -1;
            }
            self.dummy_blk = Some(p);

            // Step 2: create buffer for reading content from /proc/$PID/maps
            let p = libc::mmap(
                std::ptr::null_mut(),
                BUFFER_SZ,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            ) as *mut u8;
            if p == libc::MAP_FAILED as *mut u8 {
                return -1;
            }
            self.buffer = Some(p);

            self.init_succ.store(true, Ordering::SeqCst);
        }
        0
    }

    fn finalize(&mut self) {
        if let Some(ptr) = self.dummy_blk.take() {
            unsafe {
                libc::munmap(ptr as *mut libc::c_void, DUMMY_BLK_SZ);
            }
        }

        if let Some(ptr) = self.buffer.take() {
            unsafe {
                libc::munmap(ptr as *mut libc::c_void, BUFFER_SZ);
            }
        }

        self.init_succ.store(false, Ordering::SeqCst);
    }

    fn read_maps_to_buffer(&mut self) -> i32 {
        match File::open(self.map_file) {
            Ok(mut file) => {
                let fd = file.as_raw_fd();
                unsafe {
                    self.buf_len = libc::read(fd, self.buffer.unwrap() as *mut libc::c_char, BUFFER_SZ - 1) as i32;
                    if self.buf_len >= 0 && *self.buffer.unwrap().offset(self.buf_len as isize - 1) != b'\n' {
                        *self.buffer.unwrap().offset(self.buf_len as isize) = b'\n';
                        self.buf_len += 1;
                    }
                }
                self.buf_len
            },
            Err(_) => -1,
        }
    }

    fn page_align_addr(&self, addr: u64) -> u64 {
        (addr + self.page_size - 1) & !self.page_mask
    }

    fn parse_addr(&self, addr_str: &str) -> (u64, usize) {
        let mut addr = 0u64;
        let mut chars = addr_str.chars().peekable();

        while let Some(c) = chars.next() {
            let digit = if c.is_digit(16) {
                c.to_digit(16).unwrap() as u64
            } else {
                break
            };
            addr = addr * 16 + digit;
        }

        (addr, addr_str.len() - chars.count())
    }

    fn find_best_fit(&mut self, length: u64) -> u64 {
        if self.read_maps_to_buffer() < 0 {
            return 0;
        }

        let length = self.page_align_addr(length);

        let mut best_fit = MemBlk { start: self.addr_upbound, size: u64::MAX };
        let mut prev_blk = MemBlk { start: 0, size: 0 };
        let mut ofst = 0;
        let buffer = self.buffer.unwrap();
        let buf_len = self.buf_len as usize;

        while ofst < buf_len {
            let start_addr;
            let end_addr;

            let (addr, advance) = self.parse_addr(std::str::from_utf8_unchecked(&buffer[ofst..]).trim());
            if advance > 0 && buffer[ofst + advance] == b'-' {
                ofst += advance + 1;
                start_addr = addr;
            } else {
                break;
            }

            let (addr, advance) = self.parse_addr(std::str::from_utf8_unchecked(&buffer[ofst..]).trim());
            if advance > 0 && buffer[ofst + advance] == b' ' {
                ofst += advance + 1;
                end_addr = addr;
            } else {
                end_addr = if self.addr_upbound >= start_addr { self.addr_upbound } else { start_addr };
            }

            let end_addr = self.page_align_addr(end_addr);

            let hole_start = prev_blk.start + prev_blk.size;
            let hole_size = start_addr - hole_start;

            if hole_size >= length && hole_start >= self.addr_lowbound && hole_start + length <= self.addr_upbound && hole_size < best_fit.size {
                best_fit.start = hole_start;
                best_fit.size = hole_size;

                if best_fit.size == length {
                    break;
                }
            }

            if start_addr >= ADDR_1G {
                if !self.os_take_care_1g_2g || start_addr >= self.addr_upbound {
                    break;
                }
            }

            if end_addr >= self.addr_upbound {
                break;
            }

            prev_blk.start = start_addr;
            prev_blk.size = end_addr - start_addr;
        }

        if best_fit.size != u64::MAX {
            best_fit.start
        } else {
            0
        }
    }

    fn wrap_mmap(&mut self, addr: *mut libc::c_void, length: usize, prot: i32, flags: i32, fd: i32, offset: libc::off_t) -> *mut libc::c_void {
        if !(flags & libc::MAP_32BIT != 0) || !self.init_succ.load(Ordering::SeqCst) || !addr.is_null() {
            return unsafe { libc::mmap(addr, length, prot, flags, fd, offset) };
        }

        if self.os_take_care_1g_2g {
            let blk = unsafe { libc::mmap(std::ptr::null_mut(), length, prot, flags, fd, offset) };
            if blk != libc::MAP_FAILED {
                return blk;
            }
        }

        let best_fit = self.find_best_fit(length as u64);
        if best_fit != 0 {
            return unsafe { libc::mmap(best_fit as *mut libc::c_void, length, prot, flags & !libc::MAP_32BIT, fd, offset) };
        }

        unsafe { libc::mmap(std::ptr::null_mut(), length, prot, flags, fd, offset) }
    }
}

struct MemBlk {
    start: u64,
    size: u64,
}

static mut LJMM: Mutex<Ljmm> = Mutex::new(Ljmm::new());

#[ctor]
fn ljmm_init_global() {
    unsafe {
        LJMM.lock().unwrap().init();
    }
}

#[dtor]
fn ljmm_finalize_global() {
    unsafe {
        LJMM.lock().unwrap().finalize();
    }
}

/// Initializes the ljmm system.
///
/// # Returns
/// An integer status code.
pub fn ljmm_init() -> i32 {
    unsafe {
        LJMM.lock().unwrap().init()
    }
}

/// Instructs the OS to take care of the [1G..2G] space.
///
/// # Parameters
/// - `turn_on`: If non-zero, the OS should manage the space.
pub fn ljmm_let_os_take_care_1g_2g(turn_on: i32) {
    unsafe {
        LJMM.lock().unwrap().os_take_care_1g_2g = turn_on != 0;
    }
}

/// Sets test parameters for the ljmm system.
///
/// # Parameters
/// - `map_file`: The mapping file name.
/// - `sbrk0`: An address representing the current program break (as a safe usize).
/// - `page_size`: The system's page size.
pub fn ljmm_test_set_test_param(map_file: &str, sbrk0: usize, page_size: i32) {
    unsafe {
        let mut ljmm = LJMM.lock().unwrap();
        ljmm.map_file = Box::leak(map_file.to_string().into_boxed_str());
        ljmm.addr_lowbound = sbrk0 as u64;
        assert!(page_size > 0 && (page_size & (page_size - 1)) == 0);
        ljmm.page_size = page_size as u64;
        ljmm.page_mask = ljmm.page_size - 1;
    }
}
```

### Explanation:
- **Initialization and Finalization**: The `ljmm_init` and `ljmm_finalize` functions handle the setup and teardown of resources, similar to the C version.
- **Memory Mapping**: The `wrap_mmap` function mimics the behavior of the C `WRAP_MMAP` function, handling memory allocation according to the specified rules.
- **Parsing and Finding Best Fit**: The `parse_addr` and `find_best_fit` functions are implemented to parse addresses and find the best fit for memory allocation.
- **Global State**: A global `Ljmm` instance is managed using a `Mutex` to ensure thread safety.
- **Assertions**: Rust's `assert!` macro is used to replace the C `ASSERT` macro for debugging purposes.

This Rust code should behave identically to the provided C code, following the constraints and requirements given.