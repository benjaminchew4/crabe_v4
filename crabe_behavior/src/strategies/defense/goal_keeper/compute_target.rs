use nalgebra::Point2;
use crabe_framework::data::world::Robot;
use crabe_math::vectors;
use crate::strategies::defense::goal_keeper::{follow_enemy_direction, follow_enemy_to_ball_trajectory, follow_velocity_trajectory};
use crate::utils::closest_bot_to_point;
use crate::require;
use crate::behaviors::{Behavior, Context, State};

pub struct ComputeGoalKeepingTarget;

impl Behavior for ComputeGoalKeepingTarget {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let robot = require!(ctx.robot());
        let world = &ctx.world();
        let goal_center = world.geometry.ally_goal.line.center();

        // default target is goal center, orientation towards ball
        let mut target = goal_center;
        let mut orientation_target = Point2::new(0.0, 0.0);

        if let Some(ball) = &world.ball {
            let ball_pos = ball.position_2d();
            orientation_target = ball_pos;

            // Follow ball velocity
            if let Some(intersection) = follow_velocity_trajectory(ball, world) {
                target = intersection;
            } else if let Some(closest_enemy) = closest_bot_to_point(world.enemies_bot.values().collect(), ball_pos) {
                if let Some(intersection) = follow_enemy_to_ball_trajectory(ball, world, closest_enemy) {
                    target = intersection;
                } else if let Some(intersection) = follow_enemy_direction(world, closest_enemy) {
                    target = intersection;
                } else {
                    target.y = ball_pos.y;
                }
            } else {
                target.y = ball_pos.y;
            }
        }

        let robot_pos = robot.position();
        let current_target = ctx.target_mut();
        current_target.orientation = vectors::angle_to_point(robot_pos, orientation_target);
        current_target.position = target;

        State::Success
    }
}

