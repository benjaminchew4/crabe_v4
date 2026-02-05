use nalgebra::Point2;
use crate::behaviors::actions::move_to::MoveTo;
use crate::behaviors::actions::rotate_to::RotateTo;
use crate::behaviors::{action, par, pipe, Node};
use crate::behaviors::actions::target::ball::ComputeBallTarget;
use crate::behaviors::blackboard::InputPort;
use crate::behaviors::Node::Parallel;