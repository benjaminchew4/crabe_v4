use crate::pipeline::Pipeline;
use crate::task::{RunningTasks, TaskQueue};
use crabe_framework::runnable::{AsyncRunnable, CancellationToken, Runnable, ThreadError};
use std::thread;
use std::time::{Duration, Instant};
use tokio::runtime::Builder;

pub const TICK_DURATION: Duration = Duration::from_millis(20);

pub struct ControlLoop {
    pipeline: Pipeline,
    tick_duration: Duration,
}

impl ControlLoop {
    pub fn new(pipeline: Pipeline, tick_duration: Duration) -> Self {
        Self {
            pipeline,
            tick_duration,
        }
    }
}

impl Runnable for ControlLoop {
    fn run(&mut self, cancel: CancellationToken) -> Result<(), ThreadError> {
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
