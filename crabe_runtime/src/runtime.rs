use std::thread;
use std::time::{Duration, Instant};
use tokio::runtime::{Builder};
use crabe_framework::runnable::{AsyncRunnable, CancellationToken, Runnable, ThreadError};
use crate::pipeline::Pipeline;
use crate::task::{RunningTasks, TaskQueue};

pub const TICK_DURATION: Duration = Duration::from_millis(2000);

pub struct Runtime {
    pub tasks: TaskQueue,
    pub pipeline: Pipeline,
    pub tick_duration: Duration,
    pub async_rt: tokio::runtime::Runtime,
}


impl Runnable for Runtime {
    fn run(&mut self, cancel: CancellationToken) -> Result<(), ThreadError> {
        let tasks: Vec<_> = self.tasks.pending.drain(..).collect();

        let running = RunningTasks::start_all(&self.async_rt, tasks, cancel.clone());
        std::thread::spawn(|| {
            self.async_rt.block_on(async {
                running.join_all(|_err| { todo!()}).await
            })
        });
        while !cancel.is_cancelled() {
            let tick_start = Instant::now();
            self.pipeline.tick();
            let elapsed = tick_start.elapsed();
            if elapsed < self.tick_duration {
                thread::sleep(self.tick_duration - elapsed);
            }
        }


        Ok(())
    }
}