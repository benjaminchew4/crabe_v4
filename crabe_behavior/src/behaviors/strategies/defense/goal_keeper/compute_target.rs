use nalgebra::Point2;
use crate::behaviors::Context;
use crate::behaviors::strategies::defense::goal_keeper::{follow_enemy_direction, follow_enemy_to_ball_trajectory, follow_velocity_trajectory};
use crate::tree::{Node, State};

pub struct ComputeTarget;

impl Node<Context<'_>> for ComputeTarget {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let robot = ctx.robot();
        let world = &ctx.world;
        let goal_center = world.geometry.ally_goal.line.center();

        // default target is goal center, orientation towards ball center
        let mut target = goal_center;
        let mut orientation_target = Point2::new(0.0, 0.0);

        if let Some(ball) = &world.ball {
            let ball_pos = ball.position_2d();
            orientation_target = ball_pos;

            // follow ball velocity
            if let Some(intersection) = follow_velocity_trajectory(ball, world) {
                target = intersection;
            } else if ball.velocity.norm() < 0.1 && world.geometry.ally_penalty.is_inside(&ball_pos) {
                target = ball_pos;
                ctx.kick_power = Some(4.0);
                ctx.charge = true;
            } else if let Some(closest_enemy) = closest_bot_to_point(world.enemies_bot.values().collect(), ball_pos) {
                if let Some(intersection) = follow_enemy_to_ball_trajectory(ball, world, closest_enemy) {
                    target = intersection;
                } else if let Some(intersection) = follow_enemy_direction(world, closest_enemy) {
                    target = intersection;
                } else {
                    target = Point2::new(world.geometry.ally_goal.line.start.x, ball_pos.y);
                }
            } else {
                target = Point2::new(world.geometry.ally_goal.line.start.x, ball_pos.y);
            }
        }

        ctx.target.x = target.x;
        ctx.target.y = target.y;
        ctx.target.orientation = orientation_target;
        State::Success
    }
}
