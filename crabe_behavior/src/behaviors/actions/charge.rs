use crabe_framework::data::output::Kick;
use crate::behaviors::{Behavior, Context, State};

pub struct ChargeAction;
impl Behavior for ChargeAction {
    fn tick(&mut self, ctx: &mut Context) -> State {
        ctx.command.charge = Some(true);
        State::Success
    }
}