use crate::behaviors::{Behavior, Context, State};
use crate::require;

pub struct BallInAllyPenalty;

impl Behavior for BallInAllyPenalty {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let ball = require!(&ctx.world.ball);
        if ctx.world.geometry.ally_penalty.is_inside(&ball.position_2d()) {
            State::Success
        } else {
            State::Failure
        }
    }
}