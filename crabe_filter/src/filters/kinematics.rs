use crate::Filter;
use crabe_framework::data::fusion::FusionSnapshot;
use crabe_framework::data::world::{Robot, World};
use log::info;

#[derive(Debug)]
pub struct KinematicsFilter;

impl Filter for KinematicsFilter {
    fn apply(&self, world: &mut World, fusion: &FusionSnapshot) {
        for (id, ally_bot) in &fusion.kinematics.allies {
            let robot = world.allies_bot.entry(*id).or_insert_with(|| Robot {
                id: *id,
                ..Default::default()
            });
            robot.kinematics = ally_bot.clone();
        }

        for (id, enemy_bot) in &fusion.kinematics.enemies {
            let robot = world.enemies_bot.entry(*id).or_insert_with(|| Robot {
                id: *id,
                ..Default::default()
            });
            robot.kinematics = enemy_bot.clone();
        }

        world.ball = fusion.kinematics.ball.clone();
    }
}
