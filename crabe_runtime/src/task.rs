use std::thread;
use std::thread::JoinHandle;
use crabe_framework::runnable::{CancelToken, Runnable, ThreadError};

#[derive(Debug)]
pub struct TaskQueue {
    pending: Vec<Box<dyn Runnable>>,
}

impl TaskQueue {
    pub fn new() -> Self {
        Self { pending: Vec::new() }
    }

    pub fn add_task(&mut self, task: impl Runnable) {
        self.pending.push(Box::new(task));
    }

    pub fn drain(&mut self) -> Vec<Box<dyn Runnable>> {
        self.pending.drain(..).collect()
    }
}

pub struct RunningTasks {
    handles: Vec<JoinHandle<Result<(), ThreadError>>>,
}

impl RunningTasks {
    pub fn start_all(tasks: impl IntoIterator<Item=Box<dyn Runnable>>, cancel: CancelToken) -> RunningTasks {
        Self {
            handles: tasks.into_iter()
                .map(|mut t| {
                    let cancel = cancel.clone(); // clone for this thread
                    thread::spawn(move || t.run(cancel)) // move into closure
                })
                .collect(),
        }
    }

    pub fn join_all<F>(self, mut handle_error: F)
    where
        F: FnMut(Box<dyn std::any::Any + Send + 'static>),
    {
        for h in self.handles {
            if let Err(e) = h.join() {
                handle_error(e);
            }
        }
    }
}