use std::collections::HashMap;
use crate::role::Role;

pub trait Plan {
    fn tick<'a>(&mut self, world: &'a World) -> HashMap<u8, Box<dyn Tactic<'a>>>;
}