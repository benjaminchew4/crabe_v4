pub mod actions;
pub mod composites;
pub mod conditions;
pub mod executor;

use std::borrow::Cow;
use std::time::Instant;
use nalgebra::Point2;
use crabe_framework::data::annotation::Annotation;
use crabe_framework::data::output::{Command, CommandPatch};
use crabe_framework::data::world::{AllyInfo, Robot, World};
use crate::behaviors::composites::flow::Flow;
use crate::behaviors::composites::parallel::Parallel;
use crate::behaviors::conditions::Condition;

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum State {
    Running,
    Failure,
    Success
}

pub struct Environment<'a> {
    pub robot_id: u8,
    pub world: &'a World,
}

pub struct BehaviorFrame {
    pub command: Command,
    pub state: State,
    pub annotations: Vec<Annotation>,
}

#[derive(Default, Clone)]
pub struct Target {
    pub position: Point2<f64>,
    pub orientation: f64
}

impl Target {
    pub fn new(position: Point2<f64>, orientation: f64) -> Target {
        Target {
            position,
            orientation,
        }
    }
}


pub struct GlobalContext {
    patches: Vec<CommandPatch>,
    annotations: Vec<Annotation>,
}

pub struct Context<'a> {
    global: &'a mut GlobalContext,
    local: Cow<'a, LocalContext>,
    environment: &'a Environment<'a>,
}


impl<'a> Context<'a> {
    fn new_child(&'_ mut self) -> Context<'_> {
        Context {
            global: &mut self.global,
            local: Cow::Borrowed(&self.local),
            environment: self.environment,
        }
    }

    pub fn world(&self) -> &World {
        self.environment.world
    }
    pub fn robot(&self) -> Option<&Robot<AllyInfo>> {
        self.environment.world.allies_bot.get(&self.environment.robot_id)
    }

    pub fn timestamp(&self) -> Instant {
        self.environment.world.timestamp
    }

    pub fn commit(&mut self, patch: CommandPatch) {
        self.global.patches.push(patch);
    }

    pub fn target(&self) -> &Target {
        &self.local.target
    }

    pub fn target_mut(&mut self) -> &mut Target {
        &mut self.local.to_mut().target
    }

    pub fn annotate(&mut self, annotation: Annotation) {
        self.global.annotations.push(annotation);
    }
}


#[derive(Default, Clone)]
pub struct LocalContext {
    target: Target,
}

pub struct Output {
    pub command: Command,
    pub annotations: Vec<Annotation>,
}


pub trait Behavior: Send {
    fn name(&self) -> &'static str {
        "Unnamed"
    }
    fn tick(&mut self, ctx: &mut Context) -> State;
}

pub enum Node {
    Parallel(Parallel),
    Flow(Flow),
    Action(Box<dyn Behavior>),
    Condition(Condition),
}

impl Node {
    pub fn children(&self) -> &[Node] {
        match self {
            Node::Parallel(p) => &p.children(),
            Node::Flow(f) => &f.children(),
            _ => &[],
        }
    }
}

impl Behavior for Node {
    fn tick(&mut self, ctx: &mut Context) -> State {
        match self {
            Node::Parallel(parallel) => parallel.tick(ctx),
            Node::Flow(sequencer) => sequencer.tick(ctx),
            Node::Action(leaf) => leaf.tick(ctx),
            Node::Condition(condition) => condition.tick(ctx)
        }
    }
}

pub fn action(b: impl Behavior + 'static) -> Node {
    Node::Action(Box::new(b))
}

pub fn cond(name: &'static str, p: impl Fn(&Context) -> bool + Send + 'static) -> Node {
    Node::Condition(Condition::new(name, p))
}

pub fn seq(children: Vec<Node>) -> Node {
    Node::Flow(Flow::sequencer(children))
}

pub fn pipe(children: Vec<Node>) -> Node {
    Node::Flow(Flow::pipeline(children))
}

pub fn sel(children: Vec<Node>) -> Node {
    Node::Flow(Flow::selector(children))
}

pub fn par(children: Vec<Node>) -> Node {
    Node::Parallel(Parallel::new(children))
}