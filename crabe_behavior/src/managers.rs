pub mod simple;

use crabe_framework::data::output::CommandMap;
use crabe_framework::data::tool::ToolData;
use crabe_framework::data::world::World;

pub trait Manager: Send {
    fn step(&mut self, data: &World, tool_data: &mut ToolData) -> CommandMap;
}