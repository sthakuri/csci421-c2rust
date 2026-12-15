```rust
// FILE: src/coroutine.rs
use std::any::Any;
use nix::{unistd::gettid, sys::mman::{mmap, munmap, MapFlags, ProtFlags}, unistd::close};
use std::os::unix::io::AsRawFd;
use std::ptr;

pub const COROUTINE_DEAD: i32 = 0;
pub const COROUTINE_READY: i32 = 1;
pub const COROUTINE_RUNNING: i32 = 2;
pub const COROUTINE_SUSPEND: i32 = 3;
pub const STACK_SIZE: usize = 1024 * 1024;
pub const DEFAULT_COROUTINE: usize = 16;
pub type CoroutineFunc = fn(&mut Schedule, &mut dyn Any);

pub struct Coroutine {
    pub func: CoroutineFunc,
    pub data: Box<dyn Any>,
    pub cap: isize,
    pub size: isize,
    pub status: i32,
    pub stack: Option<Vec<u8>>,
}

pub struct Schedule {
    pub stack: Vec<u8>,
    pub nco: usize,
    pub cap: usize,
    pub running: i32,
    pub co: Vec<Option<Box<Coroutine>>>,
}

impl Schedule {
    pub fn new() -> Self {
        let stack = vec![0; STACK_SIZE];
        Schedule {
            stack,
            nco: 0,
            cap: DEFAULT_COROUTINE,
            running: -1,
            co: vec![None; DEFAULT_COROUTINE],
        }
    }

    pub fn close(&mut self) {
        for coroutine in self.co.iter_mut() {
            if let Some(mut coro) = coroutine.take() {
                free_coroutine(&mut coro);
            }
        }
    }

    pub fn new_coroutine<F>(&mut self, func: F, data: Box<dyn Any>) -> i32
    where
        F: 'static + Fn(&mut Schedule, &mut dyn Any),
    {
        let mut id = 0;
        loop {
            if self.co[id].is_none() {
                let coro = Box::new(Coroutine {
                    func,
                    data,
                    cap: STACK_SIZE as isize,
                    size: 0,
                    status: COROUTINE_READY,
                    stack: None,
                });
                self.co[id] = Some(coro);
                self.nco += 1;
                return id as i32;
            }
            id = (id + 1) % self.cap;
            if id == 0 {
                panic!("Coroutine pool is full");
            }
        }
    }

    pub fn resume(&mut self, id: i32) {
        assert!(self.running == -1);
        assert!(id >= 0 && id < self.cap as i32);
        if let Some(ref mut coro) = self.co[id as usize] {
            match coro.status {
                COROUTINE_READY => {
                    coro.func(self, &mut *(coro.data.as_mut_any().downcast_ref::<Box<dyn Any>>().unwrap()));
                    free_coroutine(coro);
                    self.co[id as usize] = None;
                    self.nco -= 1;
                    self.running = -1;
                }
                COROUTINE_SUSPEND => {
                    save_stack(&mut *coro, &self.stack);
                    self.running = id;
                    coro.status = COROUTINE_RUNNING;
                }
                _ => unreachable!(),
            }
        }
    }

    pub fn yield_coroutine(&mut self) {
        let id = self.running;
        assert!(id >= 0);
        if let Some(ref mut coro) = self.co[id as usize] {
            save_stack(&mut *coro, &self.stack);
            coro.status = COROUTINE_SUSPEND;
            self.running = -1;
        }
    }

    pub fn coroutine_status(&self, id: i32) -> i32 {
        assert!(id >= 0 && id < self.cap as i32);
        if let Some(ref coro) = self.co[id as usize] {
            coro.status
        } else {
            COROUTINE_DEAD
        }
    }

    pub fn coroutine_running(&self) -> i32 {
        self.running
    }
}

fn free_coroutine(coro: &mut Coroutine) {
    if let Some(stack) = coro.stack.take() {
        unsafe { drop(Vec::from_raw_parts(stack.as_ptr(), stack.len(), stack.capacity())) };
    }
}

fn save_stack(coro: &mut Coroutine, stack: &[u8]) {
    if coro.size < 0 {
        coro.size = stack.len() as isize;
        coro.stack = Some(vec![0; stack.len()]);
    } else if stack.len() > coro.stack.as_ref().unwrap().len() {
        let mut new_stack = vec![0; stack.len()];
        new_stack.copy_from_slice(stack);
        coro.stack = Some(new_stack);
    }
    unsafe {
        ptr::copy_nonoverlapping(stack.as_ptr(), coro.stack.as_mut().unwrap().as_mut_ptr(), stack.len());
    }
    coro.size = stack.len() as isize;
}
```