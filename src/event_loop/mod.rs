pub mod scheduler;
pub mod shared_scheduler;

use std::{
    io,
    sync::Arc,
    thread::{self, JoinHandle},
};
use shared_scheduler::SharedScheduler;

/// Owns the timer thread. Producer handles do not own the thread lifecycle.
pub struct EventLoop<E> {
    scheduler: Arc<SharedScheduler<E>>,
    timer: Option<JoinHandle<()>>,
}

impl<E: Send + 'static> EventLoop<E> {
    pub fn new() -> io::Result<Self> {
        let scheduler = Arc::new(SharedScheduler::<E>::default());
        let timer_scheduler = Arc::clone(&scheduler);
        let timer = thread::Builder::new()
            .name("minitop-timer".into())
            .spawn(move || timer_scheduler.timer_loop())?;
        Ok(Self { scheduler, timer: Some(timer) })
    }

    pub fn handle(&self) -> Arc<SharedScheduler<E>> {
        Arc::clone(&self.scheduler)
    }
}

impl<E> Drop for EventLoop<E> {
    fn drop(&mut self) {
        self.scheduler.stop();
        if let Some(timer) = self.timer.take() {
            let _ = timer.join();
        }
    }
}
