use std::thread;
use tokio::runtime::Runtime;
use tokio::task::{JoinError, JoinHandle};
use crabe_framework::runnable::{DynAsyncRunnable, CancellationToken, Runnable, ThreadError, AsyncRunnable};

pub struct TaskQueue {
    pub pending: Vec<Box<DynAsyncRunnable<'static>>>,
}

impl TaskQueue {
    pub fn new() -> Self {
        Self { pending: Vec::new() }
    }

    pub fn add_task(&mut self, task: impl AsyncRunnable + 'static) {
        //self.pending.push(DynAsyncRunnable::new_box(task));
    }

    pub fn drain(&mut self) -> Vec<Box<DynAsyncRunnable<'_>>> {
        self.pending.drain(..).collect()
    }
}

pub struct RunningTasks {
    handles: Vec<JoinHandle<Result<(), ThreadError>>>,
}

impl RunningTasks {
    pub fn start_all(rt: &Runtime, tasks: Vec<Box<DynAsyncRunnable<'static>>>, cancel: CancellationToken) -> RunningTasks {
        Self {
            handles: tasks.into_iter()
                .map(|mut t| {
                    let cancel = cancel.clone(); // clone for this thread
                    rt.spawn(async move {t.run(cancel).await})// move into closure
                })
                .collect(),
        }
    }

    pub async fn join_all<F>(self, mut handle_error: F)
    where
        F: FnMut(JoinError),
    {
        for h in self.handles {
            if let Err(e) = h.await {
                handle_error(e);
            } // TODO: handle joined results
        }
    }
}