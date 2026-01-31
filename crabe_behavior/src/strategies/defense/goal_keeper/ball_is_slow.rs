use crate::behaviors::{Behavior, Context, State};

pub struct BallIsSlow;

const SLOW_BALL_VELOCITY: f64 = 0.1;
impl Behavior for BallIsSlow {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let ball = match ctx.world.ball.as_ref() {
            Some(ball) => ball,
            None => return State::Failure,
        };
        if ball.velocity.norm() < SLOW_BALL_VELOCITY {
            State::Success
        } else {
            State::Failure
        }
    }
}