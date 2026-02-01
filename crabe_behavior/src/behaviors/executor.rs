use std::borrow::Cow;
use crabe_framework::data::output::{Command, CommandPatch};
use crate::behaviors::{Behavior, BehaviorFrame, Context, Environment, GlobalContext, LocalContext, Node, State};

pub struct Executor {
    // TODO: config
}

impl Executor {
    pub fn new() -> Self {
        Self {

        }
    }

    fn merge_patches(&self, patches: impl Iterator<Item=CommandPatch>) -> Command {
        let mut command: Command = Default::default();
        for patch in patches {
            command.apply(patch)
        }

        // TODO: handle conflicts
        command
    }


    pub fn tick(&mut self, root: &mut Node, environment: &Environment) -> BehaviorFrame {
        let mut global_context = GlobalContext {
            patches: vec![],
            annotations: vec![],
        };

        let mut context = Context {
            global: &mut global_context,
            local: Cow::Owned(LocalContext::default()),
            environment
        };

        let state = root.tick(&mut context);

        let command = self.merge_patches(global_context.patches.into_iter());

        BehaviorFrame {
            command,
            state,
            annotations: global_context.annotations,
        }
    }
}