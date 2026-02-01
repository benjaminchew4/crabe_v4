use crabe_math::vectors;
use crate::behaviors::{Behavior, Context, State, Target};

use crate::{require};
pub struct ComputeBallTarget;

impl Behavior for ComputeBallTarget {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let ball = require!(&ctx.world().ball);
        let ball_pos = ball.position_2d();
        let position = ball_pos;
        let robot = require!(ctx.robot());
        let orientation = vectors::angle_to_point(robot.position(), ball_pos);
        let target_mut = ctx.target_mut();
        target_mut.position = position;
        target_mut.orientation = orientation;
        State::Success
    }
}