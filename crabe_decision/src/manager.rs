mod simple;

use crabe_framework::data::output::CommandMap;
use crabe_framework::data::tool::ToolData;
use crabe_framework::data::world::World;

trait Manager<'a> {
    fn step(&mut self, data: &'a World, tool_data: &mut ToolData) -> CommandMap;
}