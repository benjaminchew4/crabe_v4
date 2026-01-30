use crate::bt::{Node, NodeStatus, SequenceNode, ParallelNode, Context};
use crate::nodes::{MoveToTarget, KickNode};
use crate::utils::{closest_bot_to_point};
use crabe_framework::data::geometry::Penalty;
use crabe_framework::data::world::{Ball, EnemyInfo, Robot, World};
use crabe_math::{shape::Line, vectors};
use crabe_math::vectors::vector_from_angle;
use nalgebra::Point2;
use crate::behaviors::actions::move_to::MoveTo;
use crate::behaviors::Context;
use crate::behaviors::strategies::defense::goal_keeper::clamp_target::ClampTarget;
use crate::behaviors::strategies::defense::goal_keeper::compute_target::ComputeTarget;
use crate::tree::{Node, Parallel, Sequencer};

mod compute_target;
mod clamp_target;

pub fn build_tree<'a>() -> impl Node<Context<'a>> {
    let move_node = MoveTo::new();
    let kick_node = KickNear::new(4.0);

    let move_and_kick = Parallel::new(vec![
        Box::new(move_node),
        Box::new(kick_node),
    ]);

    Sequencer::new(vec![
        Box::new(ComputeTarget),
        Box::new(ClampTarget),
        Box::new(move_and_kick),
    ])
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
    let enemy_to_ball = ball_pos - enemy.pose.position;
    let trajectory = Line::new(ball_pos, ball_pos + enemy_to_ball.normalize() * 100.);
    if let Ok(intersection) = world.geometry.ally_goal.line.intersection_segments(&trajectory) {
        return Some(intersection);
    }
    None
}

fn follow_enemy_direction(world: &World, enemy: &Robot<EnemyInfo>) -> Option<Point2<f64>> {
    let dir = vector_from_angle(enemy.pose.orientation) * 100.;
    let trajectory = Line::new(enemy.pose.position, enemy.pose.position + dir);
    if let Ok(intersection) = world.geometry.ally_goal.line.intersection_segments(&trajectory) {
        return Some(intersection);
    }
    None
}