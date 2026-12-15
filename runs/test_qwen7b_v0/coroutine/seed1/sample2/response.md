```rust
// ### FILE: src/coroutine.rs

use nix::unistd::{getcontext, setcontext, swapcontext};
use std::any::Any;
use std::mem;
use std::ptr;

pub const COROUTINE_DEAD: i32 = 0;
pub const COROUTINE_READY: i32 = 1;
pub const COROUTINE_RUNNING: i32 = 2;
pub const COROUTINE_SUSPEND: i32 = 3;
pub const STACK_SIZE: usize = 1024 * 1024;
pub const DEFAULT_COROUTINE: usize = 16;
pub type CoroutineFunc = fn(&mut Schedule, &mut dyn Any);

#[derive(Debug)]
pub struct Coroutine {
    func: CoroutineFunc,
    data: Box<dyn Any>,
    cap: isize,
    size: isize,
    status: i32,
    stack: Option<Vec<u8>>,
}

impl Coroutine {
    fn new(func: CoroutineFunc, data: Box<dyn Any>) -> Self {
        Coroutine {
            func,
            data,
            cap: 0,
            size: 0,
            status: COROUTINE_READY,
            stack: None,
        }
    }

    fn delete(&mut self) {
        if let Some(stack) = self.stack.take() {
            drop(stack); // Drop the vector to free the memory
        }
    }

    fn save_stack(&mut self, top: *const u8) {
        let dummy = 0u8;
        assert!(top as usize - &dummy as usize <= STACK_SIZE);

        if self.cap < top as usize - &dummy as usize {
            self.stack = Some(vec![0; top as usize - &dummy as usize]);
            self.cap = top as usize - &dummy as usize;
        } else {
            unsafe {
                ptr::copy_nonoverlapping(
                    &dummy as *const u8,
                    self.stack.as_mut().unwrap().as_mut_ptr(),
                    top as usize - &dummy as usize,
                );
            }
        }
        self.size = top as usize - &dummy as usize;
    }
}

pub struct Schedule {
    stack: Vec<u8>,
    nco: usize,
    cap: usize,
    running: i32,
    co: Vec<Option<Coroutine>>,
}

impl Schedule {
    pub fn open() -> Box<Self> {
        Box::new(Schedule {
            stack: vec![0; STACK_SIZE],
            nco: 0,
            cap: DEFAULT_COROUTINE,
            running: -1,
            co: vec![None; DEFAULT_COROUTINE],
        })
    }

    pub fn close(mut self) {
        for co in self.co.iter_mut() {
            if let Some(coroutine) = co.take() {
                coroutine.delete();
            }
        }
    }

    pub fn new_coroutine(&mut self, func: CoroutineFunc, data: Box<dyn Any>) -> i32 {
        let coroutine = Coroutine::new(func, data);

        if self.nco >= self.cap {
            let id = self.cap;
            self.co.resize(self.cap * 2, None);
            self.co[id] = Some(coroutine);
            self.cap *= 2;
            self.nco += 1;
            id as i32
        } else {
            for i in 0..self.cap {
                let id = (i + self.nco) % self.cap;
                if self.co[id].is_none() {
                    self.co[id] = Some(coroutine);
                    self.nco += 1;
                    return id as i32;
                }
            }
            unreachable!("Failed to find an available slot");
        }
    }

    pub fn resume(&mut self, id: i32) {
        assert_eq!(self.running, -1);
        assert!(id >= 0 && id < self.co.len() as i32);

        let coroutine = &mut self.co[id as usize].as_mut().unwrap();

        match coroutine.status {
            COROUTINE_READY => {
                getcontext(&mut coroutine.ctx);
                coroutine.ctx.uc_stack = nix::libc::stack_t {
                    ss_sp: self.stack.as_mut_ptr() as *mut _,
                    ss_size: STACK_SIZE.try_into().unwrap(),
                    ..Default::default()
                };
                coroutine.ctx.uc_link = &mut self.main;
                self.running = id;
                coroutine.status = COROUTINE_RUNNING;

                unsafe {
                    nix::libc::makecontext(
                        &mut coroutine.ctx,
                        Some(mainfunc),
                        2,
                        (self as *mut Schedule) as usize,
                        0,
                    );
                }

                swapcontext(&mut self.main, &mut coroutine.ctx);
            }
            COROUTINE_SUSPEND => {
                coroutine.save_stack(self.stack.as_ptr().offset(STACK_SIZE as isize));
                self.running = id;
                coroutine.status = COROUTINE_RUNNING;
                swapcontext(&mut self.main, &mut coroutine.ctx);
            }
            _ => {}
        }
    }

    pub fn yield_coroutine(&mut self) {
        let id = self.running;
        assert!(id >= 0);

        let coroutine = &mut self.co[id as usize].as_mut().unwrap();
        coroutine.save_stack(self.stack.as_ptr().add(STACK_SIZE));

        coroutine.status = COROUTINE_SUSPEND;
        self.running = -1;
        swapcontext(&mut coroutine.ctx, &mut self.main);
    }

    pub fn status(&self, id: i32) -> i32 {
        assert!(id >= 0 && id < self.co.len() as i32);

        if self.co[id as usize].is_none() {
            return COROUTINE_DEAD;
        }
        self.co[id as usize].as_ref().unwrap().status
    }

    pub fn running(&self) -> i32 {
        self.running
    }

    #[allow(non_snake_case)]
    fn mainfunc(arg: usize) {
        let schedule_ptr = arg as *mut Schedule;
        let id = schedule_ptr.read_volatile();
        let coroutine_ptr = &mut (*schedule_ptr).co[id as usize].as_mut().unwrap();
        coroutine_ptr.func(schedule_ptr, &mut *(coroutine_ptr.data.as_mut()));
        coroutine_ptr.delete();
        (*schedule_ptr).co[id as usize] = None;
        (*schedule_ptr).nco -= 1;
        (*schedule_ptr).running = -1;
    }
}
```