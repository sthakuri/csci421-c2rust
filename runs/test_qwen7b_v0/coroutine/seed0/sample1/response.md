### FILE: src/coroutine.rs
```rust
use nix::unistd::{getrlimit, Rlimit, Resource};
use std::any::Any;
use std::collections::VecDeque;
use std::convert::TryInto;
use std::ffi::CString;
use std::mem::MaybeUninit;
use std::os::unix::io::RawFd;
use std::slice;
use std::sync::Mutex;
use std::time::Duration;

pub const COROUTINE_DEAD: i32 = 0;
pub const COROUTINE_READY: i32 = 1;
pub const COROUTINE_RUNNING: i32 = 2;
pub const COROUTINE_SUSPEND: i32 = 3;
pub const STACK_SIZE: usize = 1024 * 1024;
pub const DEFAULT_COROUTINE: usize = 16;

pub type CoroutineFunc = fn(&mut Schedule, &mut dyn Any);

#[derive(Debug)]
pub struct Coroutine {
    pub func: CoroutineFunc,
    pub data: Box<dyn Any>,
    pub cap: usize,
    pub size: usize,
    pub status: i32,
    pub stack: Option<Vec<u8>>,
    pub context: ucontext_t,
}

#[derive(Debug)]
pub struct Schedule {
    pub stack: Vec<u8>,
    pub nco: usize,
    pub cap: usize,
    pub running: i32,
    pub co: Mutex<VecDeque<Option<Coroutine>>>,
}

fn get_stack_size() -> usize {
    let mut limit = Rlimit::new();
    match getrlimit(Resource::RLIMIT_STACK) {
        Ok(_) => {
            // If stack size is unlimited or very large, default to 1MB
            if limit.rlim_cur == libc::RLIM_INFINITY || limit.rlim_cur > STACK_SIZE as u64 {
                return STACK_SIZE;
            }
        },
        Err(_) => {}
    };
    limit.rlim_cur as usize
}

impl Coroutine {
    fn new(func: CoroutineFunc, data: Box<dyn Any>, schedule: &Schedule) -> Self {
        Coroutine {
            func,
            data,
            cap: STACK_SIZE,
            size: 0,
            status: COROUTINE_READY,
            stack: Some(vec![0; STACK_SIZE]),
            context: unsafe { MaybeUninit::zeroed().assume_init() },
        }
    }

    fn save_context(&mut self) {
        unsafe {
            getcontext(&mut self.context);
            self.context.uc_stack.ss_sp = self.stack.as_mut_ptr() as *mut c_void;
            self.context.uc_stack.ss_size = STACK_SIZE as usize;
            self.context.uc_link = &schedule.main_context;
        }
    }

    fn restore_context(&self) {
        unsafe {
            setcontext(&self.context);
        }
    }
}

impl Schedule {
    fn new() -> Self {
        Schedule {
            stack: vec![0; STACK_SIZE],
            nco: 0,
            cap: DEFAULT_COROUTINE,
            running: -1,
            co: Mutex::new(VecDeque::with_capacity(DEFAULT_COROUTINE)),
        }
    }

    fn grow(&mut self) {
        self.co.lock().unwrap().resize(self.cap * 2, None);
        self.cap *= 2;
    }

    fn find_available_slot(&mut self) -> Option<usize> {
        for i in 0..self.co.capacity() {
            let id = (i + self.nco) % self.co.capacity();
            if self.co.lock().unwrap()[id].is_none() {
                return Some(id);
            }
        }
        None
    }

    fn create_main_context(&mut self) -> Result<(), nix::Error> {
        unsafe {
            getcontext(&mut self.main_context);
            self.main_context.uc_stack.ss_sp = self.stack.as_mut_ptr() as *mut c_void;
            self.main_context.uc_stack.ss_size = STACK_SIZE as usize;
            self.main_context.uc_link = std::ptr::null_mut();
        }
        Ok(())
    }

    fn call_main_func(argp: *mut c_void) -> ! {
        let arg = argp.cast::<usize>().read_volatile();
        let schedule_ptr = arg as *const Schedule;
        let id = arg >> 32;
        let schedule = unsafe { &*(schedule_ptr) };
        let mut co = schedule.co.lock().unwrap()[id as usize].take().unwrap();

        (co.func)(&mut *schedule, &mut *co.data);
        co.status = COROUTINE_DEAD;
        schedule.co.lock().unwrap()[id as usize] = Some(co);
        schedule.running = -1;
        loop {}
    }

    static mut main_context: ucontext_t = unsafe { MaybeUninit::zeroed().assume_init() };

    fn resume(&mut self, id: i32) {
        assert!(self.running == -1);
        assert!(id >= 0 && id < self.co.lock().unwrap().len());
        let mut co = self.co.lock().unwrap()[id as usize].as_mut().unwrap();
        let status = co.status;
        match status {
            COROUTINE_READY => {
                co.save_context();
                self.running = id;
                co.status = COROUTINE_RUNNING;
                let arg = (self as *const Self).cast::<usize>().wrapping_add(id.try_into().unwrap()) << 32;
                let func_ptr = Self::call_main_func as usize;
                makecontext(&mut co.context, func_ptr as extern "C" fn(), 1, arg as *mut c_void);
                swapcontext(&self.main_context, &mut co.context);
            }
            COROUTINE_SUSPEND => {
                co.size = STACK_SIZE - co.stack.iter().position(|&x| x != 0).unwrap_or(STACK_SIZE);
                self.running = id;
                co.status = COROUTINE_RUNNING;
                swapcontext(&self.main_context, &mut co.context);
            }
            _ => unreachable!(),
        }
    }

    fn yield_self(&mut self) {
        let id = self.running;
        assert!(id >= 0);
        let co = self.co.lock().unwrap()[id as usize].as_mut().unwrap();
        assert!((co.stack.as_ptr() as usize + co.size) < self.stack.as_ptr() as usize + STACK_SIZE);
        self.stack[STACK_SIZE - co.size..].copy_from_slice(&co.stack[..co.size]);
        self.running = id;
        co.status = COROUTINE_SUSPEND;
        swapcontext(&mut co.context, &self.main_context);
    }

    fn status(&self, id: i32) -> i32 {
        assert!(id >= 0 && id < self.co.lock().unwrap().len());
        if self.co.lock().unwrap()[id as usize].is_none() {
            return COROUTINE_DEAD;
        }
        self.co.lock().unwrap()[id as usize].as_ref().unwrap().status
    }

    fn running(&self) -> i32 {
        self.running
    }
}

pub fn coroutine_open() -> Box<Schedule> {
    let mut schedule = Schedule::new();
    schedule.create_main_context().unwrap();
    Box::new(schedule)
}

pub fn coroutine_close(mut schedule: Box<Schedule>) {
    let co = schedule.co.lock().unwrap();
    for c in co.iter() {
        if let Some(coro) = c {
            drop(coro);
        }
    }
    drop(co);
    drop(schedule.stack);
}

pub fn coroutine_new(schedule: &mut Schedule, func: CoroutineFunc, data: Box<dyn Any>) -> i32 {
    if schedule.nco >= schedule.co.lock().unwrap().capacity() {
        schedule.grow();
    }
    let slot = schedule.find_available_slot().expect("No available slots");
    let co = Coroutine::new(func, data, schedule);
    schedule.co.lock().unwrap()[slot] = Some(co);
    schedule.nco += 1;
    slot as i32
}

pub fn coroutine_resume(schedule: &mut Schedule, id: i32) {
    schedule.resume(id);
}

pub fn coroutine_yield(schedule: &mut Schedule) {
    schedule.yield_self();
}

pub fn coroutine_status(schedule: &Schedule, id: i32) -> i32 {
    schedule.status(id)
}

pub fn coroutine_running(schedule: &Schedule) -> i32 {
    schedule.running
}
```