### FILE: src/coroutine.rs

```rust
use std::any::Any;
use std::mem::swap;
use std::os::unix::io::AsRawFd;
use nix::unistd::{getrlimit, setrlimit, Rlimit, Resource};
use nix::sys::mman::{mmap, MapFlags, ProtFlags, MprotectFlags, AddressSpec};
use nix::sys::signal::{sigaction, SaFlags, SigAction, SigHandler, SigSet, SIGUSR1};
use nix::libc::{c_void, c_int, ucontext_t, swapcontext, getcontext, makecontext};

pub const COROUTINE_DEAD: i32 = 0;
pub const COROUTINE_READY: i32 = 1;
pub const COROUTINE_RUNNING: i32 = 2;
pub const COROUTINE_SUSPEND: i32 = 3;
pub const STACK_SIZE: usize = 1024 * 1024;
pub const DEFAULT_COROUTINE: usize = 16;
pub type CoroutineFunc = fn(schedule: &mut Schedule, data: &mut dyn Any);
pub struct Coroutine {
    pub func: CoroutineFunc,
    pub data: Box<dyn Any>,
    pub cap: isize,
    pub size: isize,
    pub status: i32,
    pub stack: Option<Box<[u8]>>,
}
pub struct Schedule {
    pub stack: Box<[u8]>,
    pub nco: usize,
    pub cap: usize,
    pub running: i32,
    pub co: Vec<Option<Box<Coroutine>>>,
}

fn allocate_stack(size: usize) -> Box<[u8]> {
    unsafe {
        let stack_ptr = mmap(
            AddressSpec::None,
            size,
            ProtFlags::PROT_READ | ProtFlags::PROT_WRITE,
            MapFlags::MAP_PRIVATE | MapFlags::MAP_ANONYMOUS,
            -1,
            0,
        ).unwrap();
        Box::from_raw(std::slice::from_raw_parts_mut(stack_ptr as *mut u8, size))
    }
}

fn deallocate_stack(stack: Box<[u8]>) {
    unsafe {
        let stack_ptr = stack.as_mut_ptr() as *mut c_void;
        let length = stack.len();
        mman::munmap(stack_ptr, length).unwrap();
    }
}

fn setup_context(ctx: &mut ucontext_t, stack: &[u8], entry_point: extern "C" fn(ucontext_t), arg: ucontext_t) {
    unsafe {
        ctx.uc_stack.ss_sp = stack.as_ptr() as *mut c_char;
        ctx.uc_stack.ss_size = stack.len() as usize;
        ctx.uc_link = std::ptr::null_mut();
        makecontext(ctx, Some(entry_point), 1, arg);
    }
}

extern "C" fn mainfunc(arg: ucontext_t) {
    let ptr = arg as *mut Schedule;
    let id = unsafe { (*ptr).running };
    let coroutine = unsafe { (*ptr).co[id].as_mut().unwrap() };
    coroutine.func(unsafe { &mut *ptr }, &mut *(coroutine.data.as_mut()));
    destroy_coroutine(coroutine);
    unsafe { (*ptr).co[id] = None };
    unsafe { (*ptr).nco -= 1 };
    unsafe { (*ptr).running = -1 };
}

extern "C" fn sigusr1_handler(_: c_int) {}

impl Schedule {
    fn new() -> Self {
        Schedule {
            stack: allocate_stack(STACK_SIZE),
            nco: 0,
            cap: DEFAULT_COROUTINE,
            running: -1,
            co: vec![None; DEFAULT_COROUTINE],
        }
    }

    fn delete(self) {
        for coroutine in self.co.into_iter().flatten() {
            destroy_coroutine(coroutine);
        }
        deallocate_stack(self.stack);
    }

    fn create_coroutine(&mut self, func: CoroutineFunc, data: Box<dyn Any>) -> i32 {
        if self.nco >= self.cap {
            self.resize();
        }
        for (id, slot) in self.co.iter_mut().enumerate().skip(self.nco) {
            if slot.is_none() {
                *slot = Some(Box::new(Coroutine {
                    func,
                    data,
                    cap: 0,
                    size: 0,
                    status: COROUTINE_READY,
                    stack: None,
                }));
                self.nco += 1;
                return id as i32;
            }
        }
        assert!(false, "No available slots");
        -1
    }

    fn resize(&mut self) {
        self.co.extend(vec![None; self.cap]);
        self.cap *= 2;
    }

    fn save_stack(&self, coroutine: &mut Coroutine, top: *const u8) {
        let bottom = coroutine.stack.as_ref().unwrap().as_ptr();
        let size = top.offset_from(bottom) as usize;
        if coroutine.cap < size as isize {
            coroutine.stack = Some(deallocate_stack(coroutine.stack.unwrap())?);
            coroutine.cap = size as isize;
        }
        coroutine.size = size as isize;
        unsafe {
            std::ptr::copy_nonoverlapping(bottom, coroutine.stack.as_mut().unwrap().as_mut_ptr(), size);
        }
    }

    fn resume_coroutine(&mut self, id: i32) {
        assert_eq!(self.running, -1);
        let coroutine = self.co[id as usize].as_mut().unwrap();
        match coroutine.status {
            COROUTINE_READY => {
                coroutine.status = COROUTINE_RUNNING;
                self.running = id;
                setup_context(&mut coroutine.ctx, coroutine.stack.as_ref().unwrap(), mainfunc, self as *mut Schedule as ucontext_t);
                swapcontext(&self.main, &coroutine.ctx);
            }
            COROUTINE_SUSPEND => {
                self.save_stack(coroutine, coroutine.stack.as_ref().unwrap().as_ptr());
                self.running = id;
                coroutine.status = COROUTINE_RUNNING;
                swapcontext(&self.main, &coroutine.ctx);
            }
            _ => panic!("Invalid coroutine status"),
        }
    }

    fn yield_coroutine(&mut self) {
        let id = self.running;
        assert!(id >= 0);
        let coroutine = self.co[id as usize].as_mut().unwrap();
        self.save_stack(coroutine, coroutine.stack.as_ref().unwrap().as_ptr());
        coroutine.status = COROUTINE_SUSPEND;
        self.running = -1;
        swapcontext(&coroutine.ctx, &self.main);
    }
}

impl Drop for Schedule {
    fn drop(&mut self) {
        self.delete();
    }
}

fn create_main_context(schedule: &mut Schedule) {
    unsafe {
        getcontext(&mut schedule.main);
        schedule.main.uc_stack.ss_sp = schedule.stack.as_ptr() as *mut c_char;
        schedule.main.uc_stack.ss_size = STACK_SIZE;
        schedule.main.uc_link = std::ptr::null_mut();
    }
}

fn create_signal_handler() {
    let mut action = SigAction::new(
        SigHandler::SigAction(mainfunc),
        SaFlags::empty(),
        SigSet::empty(),
    );
    unsafe {
        sigaction(SIGUSR1, &action).unwrap();
    }
}

fn destroy_coroutine(coroutine: Box<Coroutine>) {
    deallocate_stack(coroutine.stack.unwrap());
}

fn coroutine_open() -> Box<Schedule> {
    create_signal_handler();
    let mut schedule = Schedule::new();
    create_main_context(&mut schedule);
    Box::new(schedule)
}

fn coroutine_close(schedule: Box<Schedule>) {
    schedule.delete();
}

fn coroutine_new(schedule: &mut Schedule, func: CoroutineFunc, data: Box<dyn Any>) -> i32 {
    schedule.create_coroutine(func, data)
}

fn coroutine_resume(schedule: &mut Schedule, id: i32) {
    schedule.resume_coroutine(id);
}

fn coroutine_yield(schedule: &mut Schedule) {
    schedule.yield_coroutine();
}

fn coroutine_status(schedule: &Schedule, id: i32) -> i32 {
    schedule.co[id as usize].as_ref().map_or(COROUTINE_DEAD, |c| c.status)
}

fn coroutine_running(schedule: &Schedule) -> i32 {
    schedule.running
}
```