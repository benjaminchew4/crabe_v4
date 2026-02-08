use std::fmt::Debug;
use crabe_framework::data::world::{AllyInfo, Robot, World};
use crate::behaviors::blackboard::{State, StateSlots};
use crate::behaviors::blackboard::RobotIntentWriters;
use crate::behaviors::Node;

pub mod defense;
mod utils;
mod hold_position;

pub trait Strategy: Send + Debug {
    fn cost(&self, robot: &Robot<AllyInfo>, world: &World) -> f64;
    fn init_state(&self) -> State { Default::default() }
    fn build_tree(&self, state: &StateSlots, intents: &RobotIntentWriters) -> Node;
}
