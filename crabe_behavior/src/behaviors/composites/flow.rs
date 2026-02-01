use std::borrow::Cow;
use crate::behaviors::{Behavior, Context, Node, State};

pub struct Flow {
    index: usize,
    children: Vec<Node>,
    mode: Mode,
}

#[derive(Eq, PartialEq, Clone, Copy)]
pub enum Mode {
    Sequencer(Pipeline),
    Selector
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Pipeline {
    Enabled,
    Disabled,
}

impl Mode {
    fn short_circuit_state(&self) -> State {
        match self {
            Mode::Sequencer(_) => State::Failure,
            Mode::Selector => State::Success,
        }
    }
}

impl Flow {
    pub fn new(children: Vec<Node>, mode: Mode) -> Flow {
        Self {
            index: 0,
            children,
            mode
        }
    }
    
    pub fn children(&self) -> &[Node] {
        &self.children
    }
    
    pub fn sequencer(children: Vec<Node>) -> Self {
        Self::new(children, Mode::Sequencer(Pipeline::Disabled))
    }

    pub fn selector(children: Vec<Node>) -> Self {
        Self::new(children, Mode::Selector)
    }

    pub fn pipeline(children: Vec<Node>) -> Self {
        Self::new(children, Mode::Sequencer(Pipeline::Enabled))
    }

    fn reset(&mut self) {
        self.index = 0;
    }
}

impl Behavior for Flow {
    fn tick(&mut self, ctx: &mut Context) -> State {
        while self.index < self.children.len() {
            let mut child_ctx = ctx.new_child();
            let child_state = self.children[self.index].tick(&mut child_ctx);

            if self.mode == Mode::Sequencer(Pipeline::Enabled) {
                if let Cow::Owned(local) = child_ctx.local {
                    ctx.local = Cow::Owned(local); // Only copy if modified
                }
            }

            match child_state {
                State::Running => return State::Running,
                s if s == self.mode.short_circuit_state() => {
                    self.reset();
                    return s;
                }
                _ => self.index += 1,
            }
        }

        self.reset();

        match self.mode.short_circuit_state() {
            State::Failure => State::Success,
            State::Success => State::Failure,
            _ => State::Success,
        }
    }
}
