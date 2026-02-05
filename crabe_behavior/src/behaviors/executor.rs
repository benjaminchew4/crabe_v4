use std::borrow::Cow;
use crabe_framework::data::annotation::AnnotationStore;
use crabe_framework::data::output::{Command, CommandPatch};
use crabe_framework::data::world::World;
use crate::behaviors::{Behavior, BehaviorFrame, Context, Node, State};
use crate::behaviors::blackboard::Blackboard;

pub struct Executor {
    blackboard: Blackboard,
    robot_id: u8
    // TODO: config
}

pub struct Environment<'a> {
    pub world: &'a World,
    pub annotations: &'a mut AnnotationStore
}

impl Executor {
    pub fn new(robot_id: u8) -> Self {
        Self {
            robot_id,
            blackboard: Default::default()
        }
    }
    
    pub fn tick(&mut self, root: &mut Node, environment: &mut Environment) -> BehaviorFrame {
        let mut context = Context {
            robot_id: &self.robot_id,
            world: environment.world,
            annotations: environment.annotations,
            blackboard: &mut self.blackboard,
        };

        let state = root.tick(&mut context);

        let command = (&self.blackboard.intents).into();
        BehaviorFrame {
            command,
            state,
        }
    }
}