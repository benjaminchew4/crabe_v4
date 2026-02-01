use crabe_framework::data::output::{CommandPatch, Kick};
use crate::behaviors::{Behavior, Context, State};

pub struct ChargeAction;
impl Behavior for ChargeAction {
    fn tick(&mut self, ctx: &mut Context) -> State {
        ctx.commit(CommandPatch::new().charge(true));
        State::Success
    }
}