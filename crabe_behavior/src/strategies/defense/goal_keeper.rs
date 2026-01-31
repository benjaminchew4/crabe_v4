use crabe_framework::data::geometry::Penalty;
use crabe_framework::data::world::{Ball, EnemyInfo, Robot, World};
use crabe_math::{shape::Line, vectors};
use crabe_math::vectors::vector_from_angle;
use nalgebra::Point2;
use crabe_framework::data::output::Kick;
use crate::behaviors::actions::move_to::MoveTo;
use crate::behaviors::actions::charge::ChargeAction;
use crate::behaviors::actions::kick::KickAction;
use crate::behaviors::{leaf, par, sel, seq, Node};
use crate::strategies::defense::goal_keeper::ball_in_ally_penalty::BallInAllyPenalty;
use crate::strategies::defense::goal_keeper::clamp_target::ClampTarget;
use crate::strategies::defense::goal_keeper::compute_target::ComputeTarget;
use crate::strategies::Strategy;

mod compute_target;
mod clamp_target;
mod ball_is_slow;
mod ball_in_ally_penalty;
mod compute_ball_target;

struct GoalKeeper {

}

impl Strategy for GoalKeeper {
    fn build_tree(&mut self) -> Node {
        let charge_and_move_to_ball = par(vec![
            leaf(MoveTo::new()),     // moves robot to ball
            leaf(ChargeAction),      // charges kicker simultaneously
        ]);

        // Clear ball sequence
        let clear_ball = seq(vec![
            leaf(BallInAllyPenalty),
            charge_and_move_to_ball,
            leaf(KickAction::new(Kick::ChipKick { power: 4.0 })),
        ]);

        // Normal goalkeeping
        let normal_goalkeeping = seq(vec![
            leaf(ComputeTarget),
            leaf(ClampTarget),
            leaf(MoveTo::new()),
        ]);

        // Top-level selector
        sel(vec![
            clear_ball,
            normal_goalkeeping,
        ])
    }
}

fn follow_velocity_trajectory(ball: &Ball, world: &World) -> Option<Point2<f64>> {
    let ball_pos = ball.position_2d();
    let ball_velocity_trajectory = Line::new(ball_pos, ball_pos + ball.velocity.xy().normalize() * 100.);
    if ball.velocity.norm() > 0.01 {
        if let Ok(intersection) = world.geometry.ally_goal.line.intersection_segments(&ball_velocity_trajectory) {
            return Some(intersection);
        }
    }
    None
}

fn follow_enemy_to_ball_trajectory(ball: &Ball, world: &World, enemy: &Robot<EnemyInfo>) -> Option<Point2<f64>> {
    let ball_pos = ball.position_2d();
    let enemy_to_ball = ball_pos - enemy.position();
    let trajectory = Line::new(ball_pos, ball_pos + enemy_to_ball.normalize() * 100.);
    if let Ok(intersection) = world.geometry.ally_goal.line.intersection_segments(&trajectory) {
        return Some(intersection);
    }
    None
}

fn follow_enemy_direction(world: &World, enemy: &Robot<EnemyInfo>) -> Option<Point2<f64>> {
    let dir = vector_from_angle(enemy.orientation()) * 100.;
    let trajectory = Line::new(enemy.position(), enemy.position() + dir);
    if let Ok(intersection) = world.geometry.ally_goal.line.intersection_segments(&trajectory) {
        return Some(intersection);
    }
    None
}