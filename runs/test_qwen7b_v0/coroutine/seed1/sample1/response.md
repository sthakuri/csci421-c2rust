### FILE: src/coroutine.rs

```rust
use nix::libc::{getcontext, makecontext, setcontext, swapcontext, ucontext_t};
use nix::sched::clone;
use nix::unistd::{close, read, write};
use nix::Error;
use std::any::Any;
use std::boxed::Box;
use std::convert::TryInto;
use std::ffi::CString;
use std::mem::transmute;
use std::os::unix::io::AsRawFd;
use std::slice::from_raw_parts_mut;

pub const COROUTINE_DEAD: i32 = 0;
pub const COROUTINE_READY: i32 = 1;
pub const COROUTINE_RUNNING: i32 = 2;
pub const COROUTINE_SUSPEND: i32 = 3;
pub const STACK_SIZE: usize = 1024 * 1024;
pub const DEFAULT_COROUTINE: usize = 16;
pub type CoroutineFunc = fn(schedule: &mut Schedule, data: &mut dyn Any);

#[derive(Debug)]
pub struct Coroutine {
    pub func: CoroutineFunc,
    pub data: Box<dyn Any>,
    pub cap: isize,
    pub size: isize,
    pub status: i32,
    pub stack: Option<Vec<u8>>,
}

impl Coroutine {
    fn new(func: CoroutineFunc, data: Box<dyn Any>, stack: Option<Vec<u8>>) -> Self {
        Coroutine {
            func,
            data,
            cap: 0,
            size: 0,
            status: COROUTINE_READY,
            stack,
        }
    }

    fn save_stack(&mut self, top: *const u8) {
        let mut dummy = 0;
        assert!(top as usize - &dummy as usize <= STACK_SIZE);
        if self.cap < top as usize - &dummy as usize {
            self.stack = Some(vec![0; top as usize - &dummy as usize]);
            self.cap = top as isize - &dummy as isize;
        }
        self.size = top as isize - &dummy as isize;
        unsafe {
            std::ptr::copy_nonoverlapping(&dummy as *const _, self.stack.as_mut().unwrap().as_mut_ptr(), self.size as usize);
        }
    }
}

#[derive(Debug)]
pub struct Schedule {
    pub stack: Vec<u8>,
    pub nco: usize,
    pub cap: usize,
    pub running: i32,
    pub co: Vec<Option<Box<Coroutine>>>,
}

impl Schedule {
    pub fn open() -> Result<Self, Error> {
        Ok(Schedule {
            stack: vec![0; STACK_SIZE],
            nco: 0,
            cap: DEFAULT_COROUTINE,
            running: -1,
            co: vec![None; DEFAULT_COROUTINE],
        })
    }

    pub fn close(mut self) {
        for coroutine in self.co.drain(..) {
            if let Some(coroutine) = coroutine {
                if let Some(stack) = coroutine.stack {
                    drop(stack);
                }
                drop(coroutine);
            }
        }
    }

    pub fn new(&mut self, func: CoroutineFunc, data: Box<dyn Any>) -> i32 {
        if self.nco >= self.cap {
            let id = self.cap;
            self.co.resize(self.cap * 2, None);
            self.co[id] = Some(Box::new(Coroutine::new(func, data, None)));
            self.cap *= 2;
            self.nco += 1;
            id.try_into().unwrap()
        } else {
            for i in 0..self.cap {
                let id = (i + self.nco) % self.cap;
                if self.co[id].is_none() {
                    self.co[id] = Some(Box::new(Coroutine::new(func, data, None)));
                    self.nco += 1;
                    return id.try_into().unwrap();
                }
            }
        }
        panic!("Failed to create coroutine");
    }

    pub fn resume(&mut self, id: i32) {
        assert_eq!(self.running, -1);
        let id = id.try_into().unwrap();
        assert!(id >= 0 && id < self.cap as i32);
        if let Some(coroutine) = &mut self.co[id] {
            match coroutine.status {
                COROUTINE_READY => {
                    getcontext(&mut coroutine.ctx);
                    coroutine.ctx.uc_stack = Some(nix::libc::stack_t {
                        ss_sp: self.stack.as_mut_ptr(),
                        ss_size: STACK_SIZE as _,
                        ..Default::default()
                    });
                    coroutine.ctx.uc_link = Some(self.main_context());
                    self.running = id as i32;
                    coroutine.status = COROUTINE_RUNNING;
                    unsafe {
                        makecontext(&mut coroutine.ctx, transmute::<_, extern "C" fn()>(&mainfunc), 2, id, &self as *const _ as usize);
                    }
                    swapcontext(self.main_context(), &mut coroutine.ctx);
                }
                COROUTINE_SUSPEND => {
                    coroutine.save_stack(self.stack.as_ptr() as *const _ + STACK_SIZE);
                    self.running = id as i32;
                    coroutine.status = COROUTINE_RUNNING;
                    swapcontext(self.main_context(), &mut coroutine.ctx);
                }
                _ => unreachable!(),
            }
        }
    }

    pub fn yield_(schedule: &mut Schedule) {
        let id = schedule.running;
        assert!(id >= 0);
        let coroutine = &mut schedule.co[id as usize].as_mut().unwrap();
        coroutine.save_stack(schedule.stack.as_ptr() as *const _ + STACK_SIZE);
        coroutine.status = COROUTINE_SUSPEND;
        schedule.running = -1;
        swapcontext(&mut coroutine.ctx, schedule.main_context());
    }

    pub fn status(&self, id: i32) -> i32 {
        let id = id.try_into().unwrap();
        assert!(id >= 0 && id < self.cap as i32);
        if let Some(coroutine) = &self.co[id] {
            return coroutine.status;
        }
        COROUTINE_DEAD
    }

    pub fn running(&self) -> i32 {
        self.running
    }

    fn main_context(&self) -> *mut ucontext_t {
        static mut MAIN_CTX: ucontext_t = unsafe { std::mem::zeroed() };
        unsafe {
            getcontext(&mut MAIN_CTX);
        }
        &mut MAIN_CTX
    }
}

extern "C" fn mainfunc(id: i32, ptr: usize) {
    let schedule = unsafe { &*(ptr as *const Schedule) };
    let coroutine = &mut schedule.co[id as usize].as_mut().unwrap();
    coroutine.func(schedule, &mut *coroutine.data);
    coroutine.status = COROUTINE_DEAD;
    schedule.running = -1;
}
```

This Rust implementation follows the same structure and behavior as the original C code while adhering to the specified rules. It uses the `nix` crate for system calls and context manipulation.