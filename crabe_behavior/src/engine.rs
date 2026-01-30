use crabe_framework::data::output::CommandMap;
use crabe_framework::data::world::World;
use crate::managers::Manager;

pub struct BehaviorEngine {
    manager: Box<dyn Manager>
}

impl BehaviorEngine {
    pub fn decide(&mut self, world: &World) -> CommandMap {
        unimplemented!();
    }
}