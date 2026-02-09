use crate::behaviors::{Behavior, Context, Status};
use crabe_framework::data::world::Pose;
use crabe_math::vectors;

use crate::behaviors::blackboard::OutputPort;
use crate::require;

#[derive(Debug)]
pub struct ComputeBallTarget {
    target: OutputPort<Pose>,
}

impl ComputeBallTarget {
    pub fn new(target: OutputPort<Pose>) -> Self {
        Self { target }
    }
}

impl Behavior for ComputeBallTarget {
    fn tick(&mut self, ctx: &mut Context) -> Status {
        let ball = require!(&ctx.world().ball);
        let robot = require!(ctx.robot());
        let ball_pos = ball.position_2d();
        ctx.set(
            &self.target,
            Pose::new(
                ball_pos,
                vectors::angle_to_point(robot.position(), ball_pos),
            ),
        );
        Status::Success
    }
}
