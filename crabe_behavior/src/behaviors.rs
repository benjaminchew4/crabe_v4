use std::time::Instant;
use crabe_framework::data::output::{Command, CommandPatch};
use crabe_framework::data::world::{AllyInfo, Robot, World};
use crate::tree::Node;
pub mod strategies;
pub mod actions;
mod utils;

pub type Behavior = Box<dyn for<'a> Node<Context<'a>>>;

#[derive(Default)]
pub struct Target {
    x: f64,
    y: f64,
    orientation: f64
}

pub struct Context<'a> {
    pub robot_id: &'a u8,
    pub world: &'a World,
    pub command: CommandPatch,
    pub target: Target
}

impl Context<'_> {
    pub fn robot(&self) -> Option<&Robot<AllyInfo>> {
        self.world.allies_bot.get(&self.robot_id)
    }

    pub fn timestamp(&self) -> Instant {
        self.world.timestamp
    }
}