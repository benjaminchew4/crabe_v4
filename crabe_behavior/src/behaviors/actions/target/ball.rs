use crabe_math::vectors;
use crate::behaviors::{Behavior, Context, State};

use crate::{require};
use crate::behaviors::blackboard::{OutputPort, Target};

pub struct ComputeBallTarget {
    target: OutputPort<Target>
}

impl ComputeBallTarget {
    pub fn new(target: OutputPort<Target>) -> Self {
        Self { target }
    }
}

impl Behavior for ComputeBallTarget {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let ball = require!(&ctx.world().ball);
        let robot = require!(ctx.robot());
        let ball_pos = ball.position_2d();
        ctx.set(&self.target, Target::new(
            ball_pos,
            vectors::angle_to_point(robot.position(), ball_pos)
        ));
        State::Success
    }
}