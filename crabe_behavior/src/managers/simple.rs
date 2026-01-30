use std::collections::HashMap;
use crabe_framework::data::output::CommandMap;
use crabe_framework::data::tool::ToolData;
use crabe_framework::data::world::World;
use crate::behavior_tree::Node;
use crate::behaviors::Context;
use crate::managers::Manager;

pub struct SimpleManager {
    strategies: HashMap<u8, Box<dyn for<'a> Node<Context<'a>>>>,
    //roles: HashMap<u8, Role>,
}

impl Manager for SimpleManager {
    fn step(&mut self, world: &World, tool_data: &mut ToolData) -> CommandMap {
        let mut commands = CommandMap::new();
        for (robot_id, strategy) in &mut self.strategies {
            let ctx = Context {
                robot_id: *robot_id,
                world,
                command: None,
            };

            strategy.tick(&ctx);

            if let Some(command) = ctx.command {
                commands.insert(*robot_id, command);
            }

        }
        //     let role = self.roles.get_mut(&robot_id).cloned();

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