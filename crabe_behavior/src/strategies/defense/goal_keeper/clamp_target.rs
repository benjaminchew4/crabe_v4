use crate::behaviors::{Behavior, Context, State};


pub struct ClampGoalKeepingTarget;

impl Behavior for ClampGoalKeepingTarget {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let target = &mut ctx.target;
        let goal_half_width = ctx.world.geometry.ally_goal.width / 2.0;
        if goal_half_width > ctx.world.geometry.robot_radius {
            target.position.y = target.
                position.y
                .clamp(-goal_half_width + ctx.world.geometry.robot_radius,
                       goal_half_width - ctx.world.geometry.robot_radius);
        }
        State::Success
    }
}