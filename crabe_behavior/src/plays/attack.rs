use crabe_framework::data::world::World;
use crate::plays::{Play, PlayStrategies};
use crate::strategies::defense::goal_keeper::GoalKeeper;
use crate::strategies::Strategy;

#[derive(Debug)]
pub struct Attack;
impl Play for Attack {
    fn generate_strategies(&self, world: &World) -> PlayStrategies {
        PlayStrategies {
            keeper: Box::new(GoalKeeper),
            outfield: vec![],
        }
    }

    fn transition(&self, world: &World) -> Option<Box<dyn Play>> {
        None
    }
}