use std::fmt::Debug;
use crate::behaviors::blackboard::{IntentsPorts, RobotIntentsPorts, StateSlots};
use crate::behaviors::Node;

pub mod defense;
mod utils;

pub trait Strategy: Send + Debug {
    fn build_tree(&mut self, state: &StateSlots, intents: &IntentsPorts) -> Node;
}
