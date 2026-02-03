
pub mod defense;
mod utils;

pub trait Strategy: Send + Debug {
    fn build_tree(&mut self) -> Node;
}

use std::fmt::Debug;
use std::time::Instant;
use crabe_framework::data::output::CommandPatch;
use crabe_framework::data::world::{AllyInfo, Robot, World};
use crate::behaviors::Node;

