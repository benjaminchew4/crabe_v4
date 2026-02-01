use crate::behaviors::actions::move_to::MoveTo;
use crate::behaviors::actions::rotate_to::RotateTo;
use crate::behaviors::{action, par, pipe, Node};
use crate::behaviors::actions::target::ball::ComputeBallTarget;
use crate::behaviors::Node::Parallel;

pub fn move_and_rotate_to_target() -> Node {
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