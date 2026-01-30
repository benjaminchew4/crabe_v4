use std::time::Duration;
use crabe_framework::data::output::Kick;
use crate::behaviors::Context;
use crate::tree::{Node, State};

const CHARGE_DURATION: Duration = Duration::from_millis(200); // TODO
pub struct KickNear {
    kick: Kick
}

impl Node<Context<'_>> for KickNear {
    fn tick(&mut self, ctx: &mut Context<'_>) -> State {
        ctx.command.kick = Some(self.kick);
        State::Success
    }
}