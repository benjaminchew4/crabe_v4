use std::sync::atomic::{AtomicBool, Ordering};

pub trait Runnable: Send + 'static {
    fn run(&mut self, cancel: CancelToken) -> Result<(), ThreadError>;
}

pub struct CancelToken {
    cancelled: AtomicBool,
}

impl CancelToken {
    pub fn new() -> Self {
        Self { cancelled: AtomicBool::new(false) }
    }

    pub fn cancel(&self) { self.cancelled.store(true, Ordering::SeqCst); }
    pub fn is_cancelled(&self) -> bool { self.cancelled.load(Ordering::SeqCst) }
}

pub enum ThreadError {
    IO(std::io::Error),
    ChannelClosed
}