use crabe_framework::data::output::CommandMap;
use crabe_framework::data::world::World;
use crate::managers::Manager;

#[derive(Debug)]
pub struct BehaviorEngine {
    manager: Box<dyn Manager>
}

impl BehaviorEngine {
    pub fn new(manager: Box<dyn Manager>) -> Self {
        Self { manager }
    }
    pub fn decide(&mut self, world: &World) -> CommandMap {

        CommandMap::new() // TODO
    }
}