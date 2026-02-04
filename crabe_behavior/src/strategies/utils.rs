use nalgebra::Point2;
use crate::behaviors::actions::move_to::MoveTo;
use crate::behaviors::actions::rotate_to::RotateTo;
use crate::behaviors::{action, par, pipe, Node};
use crate::behaviors::actions::target::ball::ComputeBallTarget;
use crate::behaviors::blackboard::InputPort;
use crate::behaviors::Node::Parallel;

pub fn move_and_rotate_to_target(target_orientation: InputPort<f64>,
                                 target_position: InputPort<Point2<f64>>) -> Node {
    par(vec![
        action(MoveTo::new()),
        action(RotateTo::new())
    ])
}

pub fn move_to_ball() -> Node {
    pipe(
        vec![
            action(ComputeBallTarget),
            move_and_rotate_to_target()
        ]
    )
}