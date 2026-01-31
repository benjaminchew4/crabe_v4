use crate::behaviors::{Behavior, Context, State};

pub struct Condition {
    name: &'static str,
    predicate: Box<dyn Fn(&Context) -> bool + Send>,
}

impl Condition
{
    pub fn new(name: &'static str, predicate: impl Fn(&Context) -> bool + Send + 'static) -> Self {
        Self { name, predicate: Box::new(predicate) }
    }
}

impl Behavior for Condition
{
    fn name(&self) -> &'static str {
        self.name
    }
    fn tick(&mut self, ctx: &mut Context) -> State {
        if (self.predicate)(ctx) {
            State::Success
        } else {
            State::Failure
        }
    }
}