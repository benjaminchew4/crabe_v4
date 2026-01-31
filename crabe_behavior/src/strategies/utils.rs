use crate::behaviors::actions::move_to::MoveTo;
use crate::behaviors::actions::rotate_to::RotateTo;
use crate::behaviors::{action, par, Node};

pub fn move_and_rotate_to_target() -> Node {
    par(vec![
        action(MoveTo::new()),
        action(RotateTo::new())
    ])
}