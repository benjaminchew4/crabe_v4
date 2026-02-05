use crabe_framework::data::output::{CommandPatch, Kick};
use crate::behaviors::{Behavior, Context, State};
use crate::behaviors::blackboard::{ActionIntent, OutputPort};

pub struct ChargeAction {
    charge_out: OutputPort<bool>
}

impl ChargeAction {
    pub fn new(charge_out: OutputPort<bool>) -> Self {
        Self { charge_out }
    }
}

impl Behavior for ChargeAction {
    fn tick(&mut self, ctx: &mut Context) -> State {
        ctx.set(&self.charge_out, true);
        State::Success
    }
}