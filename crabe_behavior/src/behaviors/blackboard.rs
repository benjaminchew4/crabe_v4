use nalgebra::{Point2, Vector3};
use crabe_framework::data::output::{Command, Kick};
use crabe_framework::data::world::RobotVelocity;

#[derive(Clone)]
pub enum ActionIntent {
    Kick(Kick),
    Dribble(f32)
}

#[derive(Clone, Default)]
pub struct Intents {
    pub movement: RobotVelocity,
    pub action: Option<ActionIntent>,
    pub charge: bool
}

impl Intents {
    pub fn reset(&mut self) {
        self.movement = Default::default();
        self.action = None;
    }
}

impl Into<Command> for &Intents {
    fn into(self) -> Command {
        let (kick, dribbler) = match self.action {
            Some(ActionIntent::Kick(kick_action)) => (Some(kick_action), 0.0),
            Some(ActionIntent::Dribble(dribble_action)) => (None, dribble_action),
            None => (None, 0.0),
        };

        Command {
            forward_velocity: self.movement.linear.x as f32, // TODO: cast this later
            left_velocity: self.movement.linear.y as f32,
            angular_velocity: self.movement.angular as f32,
            charge: self.charge,
            kick,
            dribbler,
        }
    }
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


#[derive(Default)]
pub struct Blackboard {
    pub target: Target,
    pub intents: Intents,
}

pub struct InputPort<T> {
    pub(super)slot: Slot<T>
}

impl<T> InputPort<T> {
    pub fn new(slot: Slot<T>) -> InputPort<T> {
        InputPort { slot }
    }
}

pub struct OutputPort<T> {
    pub(super)slot: Slot<T>
}

impl<T> OutputPort<T> {
    pub fn new(slot: Slot<T>) -> OutputPort<T> {
        OutputPort { slot }
    }
}

#[derive(Copy, Clone)]
pub struct Slot<T> {
    pub(super)accessor: fn(&Blackboard) -> &T,
    pub(super)accessor_mut: fn(&mut Blackboard) -> &mut T,
}

impl<T> Slot<T> {
    pub fn new(accessor: fn(&Blackboard) -> &T, accessor_mut: fn(&mut Blackboard) -> &mut T) -> Self {
        Self { accessor, accessor_mut }
    }
}

macro_rules! slot {
    ($field:ident) => {
        crate::behaviors::blackboard::Slot::new(|bb: &crate::behaviors::blackboard::Blackboard| &bb.$field, |bb: &mut crate::behaviors::blackboard::Blackboard| &mut bb.$field)
    };

    ($($field:ident).+) => {
        crate::behaviors::blackboard::Slot::new(|bb: &crate::behaviors::blackboard::Blackboard| &bb$(.$field)+, |bb: &mut crate::behaviors::blackboard::Blackboard| &mut bb$(.$field)+)
    };
}

pub(crate) use slot;