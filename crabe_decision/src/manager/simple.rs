use std::collections::HashMap;
use crabe_framework::data::output::CommandMap;
use crabe_framework::data::tool::ToolData;
use crabe_framework::data::world::World;
use crate::behavior_tree::Node;
use crate::manager::Manager;
use crate::strategy::Context;

pub struct SimpleManager<'a> {
    strategies: HashMap<u8, Box<dyn Node<Context<'a>>>>,
    //roles: HashMap<u8, Role>,
}

impl<'a> Manager<'a> for SimpleManager<'a> {
    fn step(&mut self, world: &'a World, tool_data: &mut ToolData) -> CommandMap {
        let mut commands = CommandMap::new();
        // for (robot_id, strategy) in &mut self.strategies {
        //     let role = self.roles.get_mut(&robot_id).cloned();
        //     let ctx = Context {
        //         robot_id: *robot_id,
        //         world,
        //         role,
        //         command: None,
        //     };
        // 
        //     strategy.tick(&ctx);
        // 
        //     if let Some(command) = ctx.command {
        //         commands.insert(*robot_id, command);
        //     }
        // }

        commands
    }
}