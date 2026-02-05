use crabe_framework::data::output::{CommandPatch, Kick};
use crate::behaviors::{Behavior, Context, State};
use crate::behaviors::blackboard::{ActionIntent, IntentWriter, OutputPort};

pub struct ChargeAction {
    charge_out: IntentWriter<bool>
}

impl ChargeAction {
    pub fn new(charge_out: IntentWriter<bool>) -> Self {
        Self { charge_out }
    }
}

impl Behavior for ChargeAction {
    fn tick(&mut self, ctx: &mut Context) -> State {
        ctx.commit(&self.charge_out, true);
        State::Success
    }
}