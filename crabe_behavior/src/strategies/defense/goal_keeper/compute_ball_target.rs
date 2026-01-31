use crabe_math::vectors;
use crate::behaviors::{Behavior, Context, State};

use crate::{require};
pub struct ComputeClearBallTarget;

impl Behavior for ComputeClearBallTarget {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let ball = require!(&ctx.world.ball);
        let ball_pos = ball.position_2d();
        ctx.target.x = ball_pos.x;
        ctx.target.y = ball_pos.y;
        let robot = require!(ctx.robot());
        ctx.target.orientation = vectors::angle_to_point(robot.position(), ball_pos);

        State::Success
    }
}