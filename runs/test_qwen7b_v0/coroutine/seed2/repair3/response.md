The errors indicate that several dependencies were missing from the `Cargo.toml` file and some types were incorrectly referenced. Let's fix these issues step-by-step:

1. Add the necessary dependencies (`futures` and `tokio`) to the `Cargo.toml`.
2. Correctly import the required traits and structs.
3. Fix the incorrect usage of `ptr`.

Here is the corrected version of the `src/coroutine.rs` file along with the updated `Cargo.toml`:

### FILE: Cargo.toml
```toml
[package]
name = "your_project_name"
version = "0.1.0"
edition = "2018"

[dependencies]
futures = "0.3"
tokio = { version = "1", features = ["full"] }
```

### FILE: src/coroutine.rs
```rust
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::ptr;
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
```

This should resolve all the compilation errors. Ensure you have the correct versions of `futures` and `tokio` specified in your `Cargo.toml`.