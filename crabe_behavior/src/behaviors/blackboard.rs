use nalgebra::{Point2, Vector3};
use crabe_framework::data::output::Command;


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


pub struct Blackboard {
    pub(crate) target: Target,
    pub(crate) command: Command
}

impl<'a> Blackboard {
    pub fn context(&'a mut self) -> PortContext<'a> {
        PortContext {
            blackboard: self
        }
    }
}

pub struct PortContext<'a> {
    blackboard: &'a mut Blackboard,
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
}

pub(crate) use slot;