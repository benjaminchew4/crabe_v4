use crabe_framework::runnable::{AsyncRunnable, CancellationToken, ThreadError};
use futures::future::BoxFuture;
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

type Task = dyn FnOnce(CancellationToken) -> BoxFuture<'static, Result<(), ThreadError>> + Send;
pub struct TaskQueue {
    pub pending: Vec<Box<Task>>,
}

impl TaskQueue {
    pub fn new() -> Self {
        Self {
            pending: Vec::new(),
        }
    }

    pub fn register(&mut self, runnable: impl AsyncRunnable + 'static) {
        self.pending
            .push(Box::new(move |cancel| Box::pin(runnable.run(cancel))));
    }

    pub fn drain(&mut self) -> Vec<Box<Task>> {
        self.pending.drain(..).collect()
    }
}

pub struct RunningTasks {
    handles: Vec<JoinHandle<Result<(), ThreadError>>>,
}

impl RunningTasks {
    pub fn start_all(
        rt: &Runtime,
        tasks: Vec<Box<Task>>,
        cancel: CancellationToken,
    ) -> RunningTasks {
        Self {
            handles: tasks
                .into_iter()
                .map(|mut t| {
                    let cancel = cancel.clone(); // clone for this thread
                    rt.spawn(async move { t(cancel).await }) // move into closure
                })
                .collect(),
        }
    }

    pub async fn join_all<F>(self, mut handle_error: F)
    where
        F: FnMut(ThreadError),
    {
        for h in self.handles {
            if let Ok(Err(e)) = h.await {
                handle_error(e);
            } // TODO: handle join error
        }
    }
}
