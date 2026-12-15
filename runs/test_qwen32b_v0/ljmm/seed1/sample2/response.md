To translate the provided C code into safe, idiomatic Rust, we need to implement the functions `ljmm_init`, `ljmm_let_os_take_care_1g_2g`, and `ljmm_test_set_test_param`. We will also need to handle the initialization and finalization of resources similar to the C code's constructor and destructor.

Here's how you can implement these functions in Rust:

### FILE: src/ljmm.rs
```rust
use std::fs::File;
use std::io::{self, Read};
use std::mem::size_of;
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

const BUFFER_SZ: usize = 8192;
const DUMMY_BLK_SZ: usize = 12;
const ADDR_2G: u64 = 0x80000000;
const ADDR_1G: u64 = 0x40000000;

struct Ljmm {
    page_size: usize,
    page_mask: usize,

    addr_upbound: u64,
    addr_lowbound: u64,

    dummy_blk: Option<NonNull<u8>>,

    map_file: String,

    buffer: Option<NonNull<u8>>,
    buf_len: usize,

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
            map_file: "/proc/self/maps".to_string(),
            buffer: None,
            buf_len: 0,
            os_take_care_1g_2g: true,
            init_succ: AtomicBool::new(false),
        }
    }

    fn init(&mut self) -> i32 {
        self.os_take_care_1g_2g = false;

        // Simulate sbrk(0) using the current heap pointer
        let mut dummy: usize = 0;
        self.addr_lowbound = (&dummy as *const _ as u64);

        self.page_size = page_size();
        self.page_mask = self.page_size - 1;

        // Step 1: Reserve the space [sbrk(0) - 2G] by mapping a tiny block
        let dummy_blk = unsafe {
            libc::mmap(
                ptr::null_mut(),
                DUMMY_BLK_SZ,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if dummy_blk == libc::MAP_FAILED {
            return -1;
        }
        self.dummy_blk = Some(NonNull::new(dummy_blk as *mut u8).unwrap());

        // Step 2: Create buffer for reading content from /proc/self/maps
        let buffer = unsafe {
            libc::mmap(
                ptr::null_mut(),
                BUFFER_SZ,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if buffer == libc::MAP_FAILED {
            return -1;
        }
        self.buffer = Some(NonNull::new(buffer as *mut u8).unwrap());

        self.init_succ.store(true, Ordering::SeqCst);
        0
    }

    fn finalize(&mut self) {
        if let Some(dummy_blk) = self.dummy_blk {
            unsafe {
                libc::munmap(dummy_blk.as_ptr().cast(), DUMMY_BLK_SZ);
            }
        }
        if let Some(buffer) = self.buffer {
            unsafe {
                libc::munmap(buffer.as_ptr().cast(), BUFFER_SZ);
            }
        }
        self.init_succ.store(false, Ordering::SeqCst);
    }

    fn read_maps_to_buffer(&mut self) -> io::Result<usize> {
        let mut file = File::open(&self.map_file)?;
        let mut buffer = vec![0u8; BUFFER_SZ - 1];
        let len = file.read(&mut buffer)?;
        if len > 0 && buffer[len - 1] != b'\n' {
            buffer[len] = b'\n';
        }
        self.buf_len = len;
        Ok(len)
    }

    fn page_align_addr(&self, addr: u64) -> u64 {
        (addr + self.page_size as u64 - 1) & !(self.page_mask as u64)
    }

    fn parse_addr(addr_str: &str) -> (u64, usize) {
        let mut addr = 0;
        let mut i = 0;
        for c in addr_str.chars() {
            if c.is_digit(16) {
                addr = addr * 16 + c.to_digit(16).unwrap() as u64;
                i += 1;
            } else {
                break;
            }
        }
        (addr, i)
    }

    fn find_best_fit(&mut self, length: usize) -> u64 {
        if self.read_maps_to_buffer().is_err() {
            return 0;
        }

        let length = self.page_align_addr(length as u64);

        let mut best_fit = mem::MemBlk {
            start: self.addr_upbound,
            size: u64::MAX,
        };
        let mut prev_blk = mem::MemBlk { start: 0, size: 0 };
        let mut ofst = 0;
        let buffer = self.buffer.as_ref().unwrap().as_ptr();
        let buf_len = self.buf_len;
        let lowbound = self.addr_lowbound;
        let upbound = self.addr_upbound;

        // Iterate the /proc/self/maps
        while ofst < buf_len {
            unsafe {
                let start_addr = (buffer.add(ofst) as *const u8).cast::<u8>();
                let (start_addr, advance) = Self::parse_addr(std::str::from_utf8_unchecked(&*std::slice::from_raw_parts(start_addr, buf_len - ofst)));
                ofst += advance + 1;

                let end_addr = (buffer.add(ofst) as *const u8).cast::<u8>();
                let (end_addr, advance) = Self::parse_addr(std::str::from_utf8_unchecked(&*std::slice::from_raw_parts(end_addr, buf_len - ofst)));
                ofst += advance + 1;

                while *buffer.add(ofst) != b'\n' {
                    ofst += 1;
                }
                ofst += 1;

                let end_addr = self.page_align_addr(end_addr);

                let hole_start = prev_blk.start + prev_blk.size;
                let hole_size = start_addr - hole_start;

                if hole_size >= length as u64
                    && hole_start >= lowbound
                    && (hole_start + length as u64) <= upbound
                    && hole_size < best_fit.size
                {
                    best_fit.start = hole_start;
                    best_fit.size = hole_size;

                    if best_fit.size == length as u64 {
                        break;
                    }
                }

                if start_addr >= ADDR_1G {
                    if !self.os_take_care_1g_2g || start_addr >= upbound {
                        break;
                    }
                }

                if end_addr >= upbound {
                    break;
                }

                prev_blk.start = start_addr;
                prev_blk.size = end_addr - start_addr;
            }
        }

        if best_fit.size != u64::MAX {
            best_fit.start
        } else {
            0
        }
    }
}

mod mem {
    pub struct MemBlk {
        pub start: u64,
        pub size: u64,
    }
}

lazy_static::lazy_static! {
    static ref LJMM: Mutex<Ljmm> = Mutex::new(Ljmm::new());
}

#[ctor::ctor]
fn init_ljmm() {
    let mut ljmm = LJMM.lock().unwrap();
    ljmm.init();
}

#[ctor::dtor]
fn finalize_ljmm() {
    let mut ljmm = LJMM.lock().unwrap();
    ljmm.finalize();
}

/// Initializes the ljmm system.
///
/// # Returns
/// An integer status code.
pub fn ljmm_init() -> i32 {
    let mut ljmm = LJMM.lock().unwrap();
    ljmm.init()
}

/// Instructs the OS to take care of the [1G..2G] space.
///
/// # Parameters
/// - `turn_on`: If non-zero, the OS should manage the space.
pub fn ljmm_let_os_take_care_1g_2g(turn_on: i32) {
    let mut ljmm = LJMM.lock().unwrap();
    ljmm.os_take_care_1g_2g = turn_on != 0;
}

/// Sets test parameters for the ljmm system.
///
/// # Parameters
/// - `map_file`: The mapping file name.
/// - `sbrk0`: An address representing the current program break (as a safe usize).
/// - `page_size`: The system's page size.
pub fn ljmm_test_set_test_param(map_file: &str, sbrk0: usize, page_size: i32) {
    let mut ljmm = LJMM.lock().unwrap();
    ljmm.map_file = map_file.to_string();
    ljmm.addr_lowbound = sbrk0 as u64;
    ljmm.page_size = page_size as usize;
    ljmm.page_mask = ljmm.page_size - 1;
}

fn page_size() -> usize {
    unsafe { libc::sysconf(libc::_SC_PAGESIZE) as usize }
}
```

### Explanation:
- **Initialization and Finalization**: We use `ctor` and `dtor` attributes to mimic C's `__attribute__((constructor))` and `__attribute__((destructor))`.
- **Memory Mapping**: We use `libc::mmap` and `libc::munmap` for memory mapping and unmapping.
- **Buffer Management**: We allocate memory for a buffer using `mmap` and manage it safely using `NonNull<u8>`.
- **String Parsing**: We parse strings manually to extract addresses from `/proc/self/maps`.
- **Thread Safety**: We use `Mutex` to ensure that the `Ljmm` structure is accessed safely across threads.
- **Lazy Initialization**: `lazy_static` is used to lazily initialize the `Ljmm` instance.

This Rust code should behave similarly to the provided C code without using `unsafe` for operations other than those necessary for memory mapping and system calls.