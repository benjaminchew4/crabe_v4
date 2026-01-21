#[derive(Copy, Clone, Eq, PartialEq)]
pub enum State {
    Running,
    Failure,
    Success
}

impl State {
    fn opposite(&self) -> State {
        match self {
            State::Running => State::Running,
            State::Failure => State::Success,
            State::Success => State::Failure
        }
    }
}

pub trait Node<C> {
    fn tick(&mut self, ctx: &C) -> State;
}

pub struct Sequencer<C> {
    index: usize,
    children: Vec<Box<dyn Node<C>>>,
    check_state: State
}

impl<C> Sequencer<C> {
    fn new(children: Vec<Box<dyn Node<C>>>, check_state: State) -> Sequencer<C> {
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
    fn tick(&mut self, ctx: &C) -> State {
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