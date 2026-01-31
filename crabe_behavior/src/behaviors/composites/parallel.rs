use crate::behaviors::{Behavior, Context, Node, State};

pub struct Parallel {
    pub(super)children: Vec<Node>,
    policy: FinishPolicy
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum FinishPolicy {
    FirstSuccess,
    FirstFailure,
    AllSuccess
}

impl Parallel {
    pub fn new(children: Vec<Node>) -> Self {
        Self {
            children,
            policy: FinishPolicy::AllSuccess
        }
    }

    pub fn with_policy(mut self, policy: FinishPolicy) -> Self {
        self.policy = policy;
        self
    }

    pub fn children(&self) -> &[Node] {
        &self.children
    }
}

impl Behavior for Parallel {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let mut has_failed = false;
        let mut is_running = false;
        for child in &mut self.children {
            match child.tick(ctx) {
                State::Running => is_running = true,
                State::Success => {
                    if self.policy == FinishPolicy::FirstSuccess {
                        return State::Success;
                    }
                },
                State::Failure => {
                    if self.policy == FinishPolicy::FirstFailure {
                        return State::Failure
                    }

                    has_failed = true;
                }
            }
        }

        if is_running {
            State::Running
        } else if has_failed {
            State::Failure
        } else {
            State::Success
        }
    }
}