use crabe_framework::data::output::{Command, CommandPatch};
use crabe_framework::data::world::{AllyInfo, Robot, World};

pub mod actions;

pub struct Context<'a> {
    pub robot_id: u8,
    pub world: &'a World,
    pub command: CommandPatch,
    pub target: Target
}

pub struct Target {
    x: f32,
    y: f32,
    orientation: f32
}

impl Context<'_> {
    pub fn robot(&self) -> Option<&Robot<AllyInfo>> {
        self.world.allies_bot.get(&self.robot_id)
    }
}