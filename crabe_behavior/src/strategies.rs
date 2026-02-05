use std::fmt::Debug;
use crate::behaviors::blackboard::{StateSlots};
use crate::behaviors::Node;
use crate::behaviors::blackboard::RobotIntentWriters;

pub mod defense;
mod utils;

pub trait Strategy: Send + Debug {
    fn build_tree(&mut self, state: &StateSlots, intents: &RobotIntentWriters) -> Node;
}
