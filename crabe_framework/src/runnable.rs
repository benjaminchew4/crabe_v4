use std::fmt::Debug;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
pub use tokio_util::sync::CancellationToken;

pub trait Runnable {
    fn run(&mut self, cancel: CancellationToken) -> Result<(), ThreadError>;
}

#[dynosaur::dynosaur(pub DynAsyncRunnable = dyn(box) AsyncRunnable)]
pub trait AsyncRunnable: Send {
    fn run(
        &mut self,
        cancel: CancellationToken,
    ) -> impl Future<Output = Result<(), ThreadError>> + Send;
}

/*#[derive(Clone)]
pub struct CancelToken {
    cancelled: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self { cancelled: Arc::new(AtomicBool::new(false)) }
    }

    pub fn cancel(&self) { self.cancelled.store(true, Ordering::SeqCst); }
    pub fn is_cancelled(&self) -> bool { self.cancelled.load(Ordering::SeqCst) }
}
*/
#[derive(Debug)]
pub enum ThreadError {
    IO(std::io::Error),
    ChannelClosed,
}
