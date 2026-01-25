use crabe_framework::data::fusion::FusionData;
use crabe_framework::data::world::World;

pub struct KinematicsFilter;

impl Filter for KinematicsFilter {
    fn apply(&self, world: &mut World, fusion: &FusionData) {
        for ally_bot in fusion.kinematics.allies {
            let robot = world.ally_bots.get_mut(ally_bot.id).or_default();
            robot.kinematics = ally_bot.kinematics;
        }

        for enemy_bot in fusion.kinematics.enemies {
            let robot = world.ally_bots.get_mut(enemy_bot.id).or_default();
            robot.kinematics = enemy_bot.kinematics;
        }

        world.ball = fusion.kinematics.ball.clone();
    }
}