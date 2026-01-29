use std::thread;
use std::time::{Duration, Instant};
use crabe_behavior::engine::BehaviorEngine;
use crabe_filter::{Filter, FilterChain};
use crabe_framework::data::output::{CommandMap, OutputBatch};
use crabe_framework::data::world::{World, WorldConfig};
use crabe_framework::runnable::{CancelToken, Runnable, ThreadError};
use crabe_fusion::Fusion;
use crabe_input::InputCollector;
use crabe_output::OutputDispatcher;
use crate::task::{RunningTasks, TaskQueue};

pub struct CrabeRuntime {
    pub tasks: TaskQueue,
    pub input_collector: InputCollector,
    pub fusion: Fusion,
    pub filter_chain: FilterChain,
    pub world: World,
    pub behavior: BehaviorEngine,
    pub output_dispatcher: OutputDispatcher,
    pub tick_duration: Duration,
}

impl CrabeRuntime {
    fn tick(&mut self) {
        let input = self.input_collector.process();
        let fusion = self.fusion.tick(input);
        self.filter_chain.apply(&mut self.world, &fusion);
        let commands = self.behavior.decide(&self.world);
        let output = OutputBatch {
            world_snapshot: self.world.snapshot(),
            commands
        };
        self.output_dispatcher.dispatch(output)
    }
}

impl Runnable for CrabeRuntime {
    fn run(&mut self, cancel: CancelToken) -> Result<(), ThreadError> {
        let running = RunningTasks::start_all(self.tasks.drain(), cancel.clone());
        while !cancel.is_cancelled() {
            let tick_start = Instant::now();

            self.tick();
            let elapsed = tick_start.elapsed();
            if elapsed < self.tick_duration {
                thread::sleep(self.tick_duration - elapsed);
            }
        }

        running.join_all(|_err| {  unimplemented!() });
        
        Ok(())
    }
}