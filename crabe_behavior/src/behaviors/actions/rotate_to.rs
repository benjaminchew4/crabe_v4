use crate::behaviors::{Behavior, Context, State};

pub struct RotateTo {

}

impl RotateTo {
    pub fn new() -> Self {
        Self {}
    }
}

impl Behavior for RotateTo {
    fn tick(&mut self, ctx: &mut Context) -> State {
        unimplemented!();
    }
}