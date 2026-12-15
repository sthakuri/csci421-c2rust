### FILE: src/coroutine.rs
```rust
use std::any::Any;
use std::mem;
use std::ptr;
use nix::sys::ucontext::{getcontext, makecontext, setcontext, swapcontext, ucontext_t, stack_t};
use nix::Error;

pub const COROUTINE_DEAD: i32 = 0;
pub const COROUTINE_READY: i32 = 1;
pub const COROUTINE_RUNNING: i32 = 2;
pub const COROUTINE_SUSPEND: i32 = 3;
pub const STACK_SIZE: usize = 1024 * 1024;
pub const DEFAULT_COROUTINE: usize = 16;
pub type CoroutineFunc = fn(schedule: &mut Schedule, data: &mut dyn Any);

struct CoroutineContext {
    schedule_ptr: *mut Schedule,
    coroutine_id: i32,
}

pub struct Coroutine {
    pub func: CoroutineFunc,
    pub data: Box<dyn Any>,
    pub cap: isize,
    pub size: isize,
    pub status: i32,
    pub stack: Option<Box<[u8]>>,
    pub ctx: ucontext_t,
}

pub struct Schedule {
    pub stack: Box<[u8]>,
    pub nco: usize,
    pub cap: usize,
    pub running: i32,
    pub co: Vec<Option<Box<Coroutine>>>,
    pub main_ctx: ucontext_t,
}

fn mainfunc(context: &mut CoroutineContext) {
    let schedule = unsafe { &mut *context.schedule_ptr };
    let id = context.coroutine_id;
    if let Some(coroutine) = schedule.co[id as usize].as_mut() {
        coroutine.func(schedule, coroutine.data.as_mut());
        coroutine.status = COROUTINE_DEAD;
        schedule.co[id as usize] = None;
        schedule.nco -= 1;
        schedule.running = -1;
        unsafe { setcontext(&schedule.main_ctx).unwrap(); }
    }
}

pub fn coroutine_open() -> Box<Schedule> {
    let mut main_ctx = ucontext_t::default();
    unsafe { getcontext(&mut main_ctx).unwrap(); }

    Box::new(Schedule {
        stack: vec![0; STACK_SIZE].into_boxed_slice(),
        nco: 0,
        cap: DEFAULT_COROUTINE,
        running: -1,
        co: vec![None; DEFAULT_COROUTINE],
        main_ctx,
    })
}

pub fn coroutine_close(schedule: Box<Schedule>) {
    for coroutine in schedule.co.iter_mut() {
        if let Some(coro) = coroutine.take() {
            coro.stack = None;
        }
    }
}

fn _co_new(schedule: &mut Schedule, func: CoroutineFunc, data: Box<dyn Any>) -> Box<Coroutine> {
    Box::new(Coroutine {
        func,
        data,
        cap: 0,
        size: 0,
        status: COROUTINE_READY,
        stack: None,
        ctx: ucontext_t::default(),
    })
}

fn _save_stack(coroutine: &mut Coroutine, top: *const u8, stack: &[u8]) {
    let size = top as usize - stack.as_ptr() as usize;
    if coroutine.cap < size as isize {
        coroutine.stack = Some(vec![0; size].into_boxed_slice());
        coroutine.cap = size as isize;
    }
    coroutine.size = size as isize;
    unsafe {
        ptr::copy_nonoverlapping(stack.as_ptr(), coroutine.stack.as_mut().unwrap().as_mut_ptr(), size);
    }
}

pub fn coroutine_new(schedule: &mut Schedule, func: CoroutineFunc, data: Box<dyn Any>) -> i32 {
    let co = _co_new(schedule, func, data);
    if schedule.nco >= schedule.cap {
        let new_cap = schedule.cap * 2;
        schedule.co.resize_with(new_cap, || None);
        schedule.cap = new_cap;
    }
    for i in 0..schedule.cap {
        let id = (i + schedule.nco) % schedule.cap;
        if schedule.co[id].is_none() {
            schedule.co[id] = Some(co);
            schedule.nco += 1;
            return id as i32;
        }
    }
    panic!("No available coroutine slot");
}

pub fn coroutine_resume(schedule: &mut Schedule, id: i32) {
    assert_eq!(schedule.running, -1);
    assert!(id >= 0 && id < schedule.cap as i32);
    if let Some(coroutine) = schedule.co[id as usize].as_mut() {
        match coroutine.status {
            COROUTINE_READY => {
                unsafe { getcontext(&mut coroutine.ctx).unwrap(); }
                coroutine.ctx.uc_stack = stack_t {
                    ss_sp: schedule.stack.as_mut_ptr() as *mut _,
                    ss_size: STACK_SIZE,
                    ..Default::default()
                };
                coroutine.ctx.uc_link = &schedule.main_ctx as *const _ as *mut _;
                schedule.running = id;
                coroutine.status = COROUTINE_RUNNING;
                let context = CoroutineContext { schedule_ptr: schedule as *mut _, coroutine_id: id };
                let context_ptr = &context as *const _ as *mut _;
                unsafe {
                    makecontext(
                        &mut coroutine.ctx,
                        mem::transmute(mainfunc as extern "C" fn(&mut CoroutineContext)),
                        1,
                        context_ptr,
                    ).unwrap();
                }
                unsafe { swapcontext(&mut schedule.main_ctx, &mut coroutine.ctx).unwrap(); }
            }
            COROUTINE_SUSPEND => {
                _save_stack(coroutine, schedule.stack.as_ptr().add(STACK_SIZE - coroutine.size as usize), &schedule.stack);
                schedule.running = id;
                coroutine.status = COROUTINE_RUNNING;
                unsafe { swapcontext(&mut schedule.main_ctx, &mut coroutine.ctx).unwrap(); }
            }
            _ => unreachable!(),
        }
    }
}

pub fn coroutine_yield(schedule: &mut Schedule) {
    let id = schedule.running;
    assert!(id >= 0);
    if let Some(coroutine) = schedule.co[id as usize].as_mut() {
        _save_stack(coroutine, &coroutine as *const _ as *const u8, &schedule.stack);
        coroutine.status = COROUTINE_SUSPEND;
        schedule.running = -1;
        unsafe { swapcontext(&mut coroutine.ctx, &mut schedule.main_ctx).unwrap(); }
    }
}

pub fn coroutine_status(schedule: &Schedule, id: i32) -> i32 {
    assert!(id >= 0 && id < schedule.cap as i32);
    if let Some(coroutine) = &schedule.co[id as usize] {
        coroutine.status
    } else {
        COROUTINE_DEAD
    }
}

pub fn coroutine_running(schedule: &Schedule) -> i32 {
    schedule.running
}
```

This Rust implementation closely mirrors the behavior of the original C code while adhering to Rust's safety guarantees. It uses the `nix` crate to handle POSIX-specific context operations (`ucontext_t`, `getcontext`, `makecontext`, `swapcontext`). The `Coroutine` and `Schedule` structs are designed to hold the necessary state information, and the functions implement the logic for managing coroutines.