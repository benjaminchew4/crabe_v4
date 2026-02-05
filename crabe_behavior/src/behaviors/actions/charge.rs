use crabe_framework::data::output::{CommandPatch, Kick};
use crate::behaviors::{Behavior, Context, State};
use crate::behaviors::blackboard::{ActionIntent, IntentPort, OutputPort};

pub struct ChargeAction {
    charge_out: IntentPort<bool>
}

impl ChargeAction {
    pub fn new(charge_out: IntentPort<bool>) -> Self {
        Self { charge_out }
    }
}

impl Behavior for ChargeAction {
    fn tick(&mut self, ctx: &mut Context) -> State {
        ctx.commit(&self.charge_out, true);
        State::Success
    }
}