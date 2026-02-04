use std::thread;
use std::time::{Duration, Instant};
use crabe_framework::runnable::{CancelToken, Runnable, ThreadError};
use crate::pipeline::Pipeline;
use crate::task::{RunningTasks, TaskQueue};

pub const TICK_DURATION: Duration = Duration::from_millis(2000);

#[derive(Debug)]
pub struct Runtime {
    pub tasks: TaskQueue,
    pub pipeline: Pipeline,
    pub tick_duration: Duration,
}


impl Runnable for Runtime {
    fn run(&mut self, cancel: CancelToken) -> Result<(), ThreadError> {
        let running = RunningTasks::start_all(self.tasks.drain(), cancel.clone());
        while !cancel.is_cancelled() {
            let tick_start = Instant::now();
            self.pipeline.tick();
            let elapsed = tick_start.elapsed();
            if elapsed < self.tick_duration {
                thread::sleep(self.tick_duration - elapsed);
            }
        }

        running.join_all(|_err| {  todo!() });

        Ok(())
    }
}