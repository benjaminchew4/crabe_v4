use crabe_framework::data::fusion::{FusionSnapshot};
use crabe_framework::data::world::World;
use log::info;
use crate::Filter;

#[derive(Debug)]
pub struct KinematicsFilter;

impl Filter for KinematicsFilter {
    fn apply(&self, world: &mut World, fusion: &FusionSnapshot) {
        for (id, ally_bot) in &fusion.kinematics.allies {
            let robot = world.allies_bot.entry(*id).or_default();
            info!("inserting ally robot");
            robot.kinematics = ally_bot.clone();
        }

        for (id, enemy_bot) in &fusion.kinematics.enemies {
            let robot = world.enemies_bot.entry(*id).or_default();
            robot.kinematics = enemy_bot.clone();
        }

        world.ball = fusion.kinematics.ball.clone();
    }
}