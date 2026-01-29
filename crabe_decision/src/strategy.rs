use crabe_framework::data::output::Command;
use crabe_framework::data::world::World;
use crate::behavior_tree::Node;

pub struct Context<'a> {
    pub robot_id: u8,
    pub world: &'a World,
    pub command: Option<Command>,
}

//pub trait Strategy<'a> = Node<Context<'a>>;