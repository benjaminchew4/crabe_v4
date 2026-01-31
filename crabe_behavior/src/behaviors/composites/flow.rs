use crate::behaviors::{Behavior, Context, Node, State};

pub struct Flow {
    index: usize,
    children: Vec<Node>,
    check_state: State,
}

impl Flow {
    pub fn new(children: Vec<Node>, check_state: State) -> Flow {
        Self {
            index: 0,
            children,
            check_state
        }
    }
    
    pub fn children(&self) -> &[Node] {
        &self.children
    }
    
    pub fn sequencer(children: Vec<Node>) -> Self {
        Self::new(children, State::Failure)
    }

    pub fn selector(children: Vec<Node>) -> Self {
        Self::new(children, State::Success)
    }

    fn reset(&mut self) {
        self.index = 0;
    }
}

impl Behavior for Flow {
    fn tick(&mut self, ctx: &mut Context) -> State {
        while self.index < self.children.len() {
            let child_state = self.children[self.index].tick(ctx);

            match child_state {
                State::Running => return State::Running,
                s if s == self.check_state => {
                    self.reset();
                    return s;
                }
                _ => self.index += 1,
            }
        }

        self.reset();
        match self.check_state {
            State::Failure => State::Success,
            State::Success => State::Failure,
            _ => State::Success,
        }
    }
}
