use crabe_behavior::engine::BehaviorEngine;
use crabe_filter::{Filter, FilterChain};
use crabe_framework::data::annotation::AnnotationStore;
use crabe_framework::data::output::OutputBatch;
use crabe_framework::data::world::World;
use crabe_fusion::Fusion;
use crabe_input::InputCollector;
use crabe_output::OutputDispatcher;
use tracing::info;

#[derive(Debug)]
pub struct Pipeline {
    pub world: World,
    pub input_collector: InputCollector,
    pub fusion: Fusion,
    pub filter_chain: FilterChain,
    pub behavior: BehaviorEngine,
    pub output_dispatcher: OutputDispatcher,
    pub annotations: AnnotationStore,
}

impl Pipeline {
    pub fn tick(&mut self) {
        let input = self.input_collector.process();
        let fusion = self.fusion.tick(input);
        //info!("fusion: {:?}", fusion);
        self.filter_chain.apply(&mut self.world, &fusion);
        //info!("world: {:?}", self.world);
        let commands = self.behavior.decide(&self.world, &mut self.annotations);
        let output = OutputBatch {
            world_snapshot: self.world.snapshot(),
            commands,
        };
        self.output_dispatcher.dispatch(output)
    }
}
