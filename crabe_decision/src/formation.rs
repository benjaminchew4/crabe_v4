use std::collections::HashMap;
use crate::role::Role;

pub trait Formation {
    fn assign_roles(&mut self) -> HashMap<u8, Role>;
}