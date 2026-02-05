use std::marker::PhantomData;
use nalgebra::{Point2, Vector3};
use crabe_behavior_derive::{IntentPorts, Slots};
//use crabe_behavior_derive::{IntentPorts, Slots};
use crabe_framework::data::output::{Command, Kick};
use crabe_framework::data::world::RobotVelocity;

pub struct Slot<P, T> {
    pub(super) accessor: fn(&P) -> &T,
    pub(super) accessor_mut: fn(&mut P) -> &mut T,
}

impl<P, T> Copy for Slot<P, T> {}

impl<P, T> Clone for Slot<P, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Slot<State, T> {
    pub fn output(self) -> OutputPort<T> { OutputPort::new(self) }
    pub fn input(self) -> InputPort<T> { InputPort::new(self) }
}

impl<T> Slot<RobotIntent, T> {
    pub fn intent(self) -> IntentPort<T> { IntentPort::new(self) }
}

impl<P, T> Slot<P, T> {
    pub fn new(accessor: fn(&P) -> &T, accessor_mut: fn(&mut P) -> &mut T) -> Self {
        Self { accessor, accessor_mut }
    }
}

#[derive(Clone)]
pub enum ActionIntent {
    Kick(Kick),
    Dribble(f32),
}
#[derive(Clone, Default, IntentPorts)]
pub struct RobotIntent {
    pub movement: RobotVelocity,
    pub action: Option<ActionIntent>,
    pub charge: bool,
}

impl RobotIntent {
    pub fn reset(&mut self) {
        self.movement = Default::default();
        self.action = None;
    }
}

impl Into<Command> for &RobotIntent {
    fn into(self) -> Command {
        let (kick, dribbler) = match self.action {
            Some(ActionIntent::Kick(kick_action)) => (Some(kick_action), 0.0),
            Some(ActionIntent::Dribble(dribble_action)) => (None, dribble_action),
            None => (None, 0.0),
        };

        Command {
            forward_velocity: self.movement.linear.x as f32,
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
    pub orientation: f64,
}

impl Target {
    pub fn new(position: Point2<f64>, orientation: f64) -> Self {
        Self { position, orientation }
    }
}

#[derive(Default, Clone, Slots)]
pub struct State {
    pub target: Target,
}

#[derive(Default)]
pub struct Blackboard {
    pub state: State,
    pub intents: RobotIntent,
}

#[derive(Copy, Clone)]
pub struct InputPort<T> {
    pub(super) slot: Slot<State, T>,
}

impl<T> InputPort<T> {
    pub fn new(slot: Slot<State, T>) -> Self { Self { slot } }
}

#[derive(Copy, Clone)]
pub struct OutputPort<T> {
    pub(super) slot: Slot<State, T>,
}

impl<T> OutputPort<T> {
    pub fn new(slot: Slot<State, T>) -> Self { Self { slot } }
}

pub struct IntentPort<T> {
    pub(super) slot: Slot<RobotIntent, T>,
}

impl<T> IntentPort<T> {
    pub fn new(slot: Slot<RobotIntent, T>) -> Self { Self { slot } }
}

impl<T> Copy for IntentPort<T> {}

impl<T> Clone for IntentPort<T> {
    fn clone(&self) -> Self {
        *self
    }
}