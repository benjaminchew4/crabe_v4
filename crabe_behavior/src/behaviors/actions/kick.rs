use std::time::Duration;
use crabe_framework::data::output::{CommandPatch, Kick};
use crate::behaviors::{Behavior, Context, State};

const CHARGE_DURATION: Duration = Duration::from_millis(200); // TODO
pub struct KickAction {
    kick: Kick
}

impl KickAction {
    pub fn new(kick: Kick) -> KickAction {
        KickAction {
            kick
        }
    }
}

impl Behavior for KickAction {
    fn tick(&mut self, ctx: &mut Context) -> State {
        ctx.commit(CommandPatch::new().kick(self.kick));
        State::Success
    }
}