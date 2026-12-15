### FILE: src/ljmm.rs
```rust
use std::fs::File;
use std::io::{Read, Write};
use std::mem::{self, align_of};
use std::os::unix::prelude::*;
use std::process::Command;

#[derive(Debug)]
struct Ljmm {
    page_size: usize,
    page_mask: usize,

    addr_upbound: usize,
    addr_lowbound: usize,

    dummy_blk: Option<Vec<u8>>,
    map_file: &'static str,

    buffer: Option<Vec<u8>>,
    buf_len: usize,

    os_take_care_1g_2g: bool,
    init_succ: bool,
}

const BUFFER_SZ: usize = 8192;
const DUMMY_BLK_SZ: usize = 12;
const ADDR_2G: usize = 0x80000000;
const ADDR_1G: usize = 0x40000000;

impl Ljmm {
    fn new() -> Self {
        Ljmm {
            page_size: 0,
            page_mask: 0,

            addr_upbound: 0,
            addr_lowbound: 0,

            dummy_blk: None,
            map_file: "/proc/self/maps",

            buffer: None,
            buf_len: 0,

            os_take_care_1g_2g: true,
            init_succ: false,
        }
    }

    fn init(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.os_take_care_1g_2g = cfg!(not(debug_assertions));

        self.addr_lowbound = unsafe { libc::sbrk(0) as usize };
        self.addr_upbound = ADDR_2G;

        self.page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE)? as usize };
        self.page_mask = self.page_size - 1;

        // Step 1: mmap() a tiny block to prevent heap from growing
        let dummy_blk = unsafe {
            libc::mmap(
                null_mut(),
                DUMMY_BLK_SZ,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };

        if dummy_blk == libc::MAP_FAILED {
            return Err("Failed to mmap dummy block".into());
        }
        self.dummy_blk = Some(Vec::from_raw_parts(dummy_blk as *mut u8, DUMMY_BLK_SZ, DUMMY_BLK_SZ));

        self.buffer = Some(vec![0; BUFFER_SZ]);

        self.init_succ = true;
        Ok(())
    }

    fn finalize(&mut self) {
        if let Some(ref mut dummy_blk) = self.dummy_blk {
            unsafe {
                libc::munmap(dummy_blk.as_ptr() as *mut libc::c_void, dummy_blk.len());
                dummy_blk.clear();
            }
        }

        if let Some(ref mut buffer) = self.buffer {
            unsafe {
                libc::munmap(buffer.as_ptr() as *mut libc::c_void, buffer.len());
                buffer.clear();
            }
        }

        self.init_succ = false;
    }

    fn read_maps_to_buffer(&mut self) -> Result<usize, Box<dyn std::error::Error>> {
        let mut file = File::open(self.map_file)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;

        let mut buffer = self.buffer.take().unwrap();
        buffer.truncate(BUFFER_SZ);
        buffer.copy_from_slice(contents.as_bytes());

        let len = buffer.len();
        if len > 0 && buffer[len - 1] != b'\n' {
            buffer.push(b'\n');
        }

        self.buffer = Some(buffer);
        self.buf_len = len;
        Ok(len)
    }

    fn page_align_addr(addr: usize) -> usize {
        (addr + align_of::<usize>() - 1) & !(align_of::<usize>() - 1)
    }

    fn parse_addr(addr_str: &str) -> Result<(usize, usize), Box<dyn std::error::Error>> {
        let mut addr = 0;
        for c in addr_str.chars() {
            if c.is_ascii_digit() {
                addr = addr * 16 + c.to_digit(16).unwrap() as usize;
            } else if c.to_ascii_lowercase() >= 'a' && c.to_ascii_lowercase() <= 'f' {
                addr = addr * 16 + 10 + c.to_digit(16).unwrap() as usize;
            } else {
                break;
            }
        }
        Ok((addr, addr_str.len()))
    }

    fn find_best_fit(&mut self, length: usize) -> Result<Option<usize>, Box<dyn std::error::Error>> {
        if self.read_maps_to_buffer()? == 0 {
            return Ok(None);
        }

        let length = Self::page_align_addr(length);

        let mut best_fit = (-1, 0);
        let mut prev_blk = (0, 0);
        let mut buffer = self.buffer.as_ref().unwrap();
        let mut ofst = 0;
        let buf_len = buffer.len();

        while ofst < buf_len {
            let (start_addr, advance) = Self::parse_addr(&buffer[ofst..])?;
            ofst += advance + 1;

            let mut end_addr = start_addr;
            if ofst < buf_len && buffer[ofst].is_ascii_whitespace() {
                ofst += 1;
                while ofst < buf_len && buffer[ofst] != b'\n' {
                    ofst += 1;
                }
                if ofst < buf_len {
                    end_addr = Self::page_align_addr(Self::parse_addr(&buffer[ofst..])?.0);
                }
            }

            let hole_start = prev_blk.0 + prev_blk.1;
            let hole_size = end_addr - hole_start;

            if hole_size >= length
                && hole_start >= self.addr_lowbound
                && hole_start + length <= self.addr_upbound
                && hole_size < best_fit.0
            {
                best_fit = (hole_start, hole_size);

                if best_fit.0 + best_fit.1 == length {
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

            prev_blk = (start_addr, end_addr - start_addr);
        }

        Ok(best_fit.0 != -1.then_some(best_fit.0))
    }
}

static mut LJMM: Ljmm = Ljmm::new();

#[no_mangle]
pub extern "C" fn ljmm_init() -> i32 {
    match unsafe { &mut LJMM }.init() {
        Ok(_) => 0,
        Err(e) => {
            eprintln!("Failed to initialize ljmm: {}", e);
            1
        }
    }
}

#[no_mangle]
pub extern "C" fn ljmm_let_os_take_care_1g_2g(turn_on: i32) {
    unsafe { LJMM.os_take_care_1g_2g = turn_on != 0 };
}

#[no_mangle]
pub extern "C" fn ljmm_test_set_test_param(map_file: &str, sbrk0: usize, page_size: i32) {
    unsafe {
        LJMM.map_file = map_file;
        LJMM.addr_lowbound = sbrk0;

        assert!(page_size.is_power_of_two(), "Page size must be a power of two");
        LJMM.page_size = page_size as usize;
        LJMM.page_mask = LJMM.page_size - 1;
    }
}
```