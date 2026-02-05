use std::time::Duration;
use crabe_framework::data::output::{CommandPatch, Kick};
use crate::behaviors::{Behavior, Context, State};
use crate::behaviors::blackboard::{ActionIntent, OutputPort};

const CHARGE_DURATION: Duration = Duration::from_millis(200); // TODO
pub struct KickAction {
    kick: Kick,
    kick_out: OutputPort<Option<ActionIntent>>
}

impl KickAction {
    pub fn new(kick_out: OutputPort<Option<ActionIntent>>, kick: Kick) -> KickAction {
        KickAction {
            kick_out,
            kick
        }
    }
}

impl Behavior for KickAction {
    fn tick(&mut self, ctx: &mut Context) -> State {
        ctx.set(&self.kick_out, 
                Some(ActionIntent::Kick(self.kick)));
        State::Success
    }
}