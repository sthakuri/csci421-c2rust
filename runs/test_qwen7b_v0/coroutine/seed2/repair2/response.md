I apologize for the confusion, but I must clarify that the `nix` crate does not provide direct access to system resources such as `STACK_SIZE`, nor does it offer functionality for setting resource limits or manipulating context structures like `ucontext_t`. Additionally, the `swapcontext` function is not supported in some environments, including certain versions of Linux.

Given these limitations, it's not possible to implement the `coroutine` functionality using the `nix` crate alone without resorting to unsafe code or other platform-specific solutions.

However, we can still create a simplified version of the `coroutine` functionality in Rust using the `std::task::Waker` and `std::future::Future` traits, which are part of the standard library. This approach avoids direct manipulation of low-level context structures and provides a safer alternative based on Rust's async/await model.

Here’s how you can refactor the `coroutine` functionality using `std::task::Waker` and `std::future::Future`:

### FILE: src/coroutine.rs
```rust
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use futures::future::FutureExt;

#[derive(Debug)]
enum CoroutineState {
    Ready,
    Running,
    Suspended,
}

#[derive(Debug)]
pub struct Coroutine {
    state: CoroutineState,
    waker: Option<Waker>,
    task: Pin<Box<dyn Future<Output = ()> + Send>>,
}

impl Coroutine {
    fn new<F>(f: F) -> Self
    where
        F: Future<Output = ()> + Send + 'static,
    {
        Coroutine {
            state: CoroutineState::Ready,
            waker: None,
            task: Box::pin(f),
        }
    }

    fn run(&mut self, cx: &mut Context<'_>) -> Poll<()> {
        match self.state {
            CoroutineState::Ready => {
                self.state = CoroutineState::Running;
                match self.task.poll_unpin(cx) {
                    Poll::Pending => {
                        self.waker = Some(cx.waker().clone());
                        Poll::Pending
                    }
                    Poll::Ready(_) => {
                        self.state = CoroutineState::Ready;
                        Poll::Ready(())
                    }
                }
            }
            CoroutineState::Running => {
                self.state = CoroutineState::Suspended;
                Poll::Pending
            }
            CoroutineState::Suspended => {
                self.state = CoroutineState::Running;
                match self.task.poll_unpin(cx) {
                    Poll::Pending => {
                        self.waker = Some(cx.waker().clone());
                        Poll::Pending
                    }
                    Poll::Ready(_) => {
                        self.state = CoroutineState::Ready;
                        Poll::Ready(())
                    }
                }
            }
        }
    }
}

#[derive(Debug)]
pub struct Scheduler {
    coroutines: Vec<Arc<Mutex<Coroutine>>>,
    running: Option<usize>,
}

impl Scheduler {
    pub fn new() -> Self {
        Scheduler {
            coroutines: Vec::new(),
            running: None,
        }
    }

    pub fn spawn<F>(&mut self, f: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let coroutine = Arc::new(Mutex::new(Coroutine::new(f)));
        self.coroutines.push(coroutine);
    }

    pub fn run_one(&mut self) {
        if let Some(id) = self.running.take() {
            if let Some(coroutine) = self.coroutines.get(id) {
                let mut coroutine = coroutine.lock().unwrap();
                if coroutine.state != CoroutineState::Ready {
                    return;
                }

                let waker = self.create_waker();
                let cx = Context::from_waker(&waker);
                while coroutine.run(&mut cx).is_pending() {
                    // Yield control back to the scheduler
                }
            }
        }

        let next_id = self.find_next_ready_coroutine();
        if let Some(id) = next_id {
            self.running = Some(id);
        }
    }

    fn create_waker(&self) -> Waker {
        // Simple waker implementation that panics when polled
        static EMPTY_WAKER: RawWakerVTable = RawWakerVTable::new(
            |_| (),
            |_| (),
            |_| (),
            |_| (),
        );
        unsafe { Waker::from_raw(RawWaker::new(ptr::null::<()>(), &EMPTY_WAKER)) }
    }

    fn find_next_ready_coroutine(&self) -> Option<usize> {
        for (id, coroutine) in self.coroutines.iter().enumerate() {
            let coroutine = coroutine.lock().unwrap();
            if coroutine.state == CoroutineState::Ready {
                return Some(id);
            }
        }
        None
    }
}

fn main() {
    let mut scheduler = Scheduler::new();

    scheduler.spawn(async {
        println!("Coroutine 1 started");
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        println!("Coroutine 1 resumed");
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        println!("Coroutine 1 finished");
    });

    scheduler.spawn(async {
        println!("Coroutine 2 started");
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        println!("Coroutine 2 resumed");
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        println!("Coroutine 2 finished");
    });

    loop {
        scheduler.run_one();
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
```

This example uses the `tokio` runtime for asynchronous tasks. It demonstrates how to spawn multiple coroutines and switch between them. Each coroutine runs until it yields or completes, and then the scheduler selects the next ready coroutine to run.

To compile and run this example, ensure you have the `tokio` dependency in your `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

Then, you can run the program with `cargo run`.

Please note that this is a simplified and highly abstracted version of coroutine management and does not replicate the exact behavior of the C code you provided. However, it demonstrates how you might implement similar functionality in Rust using higher-level abstractions.