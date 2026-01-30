#[derive(Copy, Clone, Eq, PartialEq)]
pub enum State {
    Running,
    Failure,
    Success
}

pub trait Node<C>: Send {
    fn tick(&mut self, ctx: &mut C) -> State;
}

pub struct Sequencer<C> {
    index: usize,
    children: Vec<Box<dyn Node<C>>>,
    check_state: State
}

impl<C> Sequencer<C> {
    pub(crate) fn new(children: Vec<Box<dyn Node<C>>>, check_state: State) -> Sequencer<C> {
        Self {
            index: 0,
            children,
            check_state
        }
    }

    pub fn new_sequencer(children: Vec<Box<dyn Node<C>>>) -> Self {
        Self::new(children, State::Failure)
    }

    pub fn new_selector(children: Vec<Box<dyn Node<C>>>) -> Self {
        Self::new(children, State::Success)
    }
}

impl<C> Node<C> for Sequencer<C> {
    fn tick(&mut self, ctx: &mut C) -> State {
        let mut state = State::Success; // TODO
        while self.index < self.children.len() {
            state = self.children[self.index].tick(ctx);
            if (State::Running == state) {
                return State::Running;
            } else if (self.check_state == state) {
                return state;
            }

            self.index += 1;
        }

        state
    }
}

pub struct Parallel<C> {
    children: Vec<Box<dyn Node<C>>>,
    failure_any: bool, // TODO: what if all nodes fail?
    success_any: bool
}

impl<C> Parallel<C> {

}

impl<C> Node<C> for Parallel<C> {
    fn tick(&mut self, ctx: &mut C) -> State {
        let mut state = State::Success;
        for child in &mut self.children {
            match child.tick(ctx) {
                State::Running => state = State::Running,
                State::Success => {
                    if self.success_any {
                        return State::Success;
                    }
                },
                State::Failure => {
                    if self.failure_any {
                        return State::Failure
                    }
                }
            }
        }

        state
    }
}