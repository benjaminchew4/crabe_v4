use std::collections::HashMap;
use crabe_framework::data::output::{CommandMap, CommandPatch};
use crabe_framework::data::tool::ToolData;
use crabe_framework::data::world::World;
use crate::behaviors::Context;
use crate::strategies::Strategy;
use crate::managers::Manager;

#[derive(Debug)]
pub struct SimpleManager {
    strategies: HashMap<u8, Box<dyn Strategy>>,
    //roles: HashMap<u8, Role>,
}

impl SimpleManager {
    pub fn new() -> Self {
        Self {
            strategies: HashMap::new(),
        }
    }
}

impl Manager for SimpleManager {
    // fn step(&mut self, world: &World, tool_data: &mut ToolData) -> CommandMap {
    //     let mut commands = CommandMap::new();
    //     
    //     for (robot_id, strategy) in &mut self.strategies {
    //         let command =
    //         let mut ctx = Context {
    //             robot_id,
    //             world,
    //             target: Default::default(),
    //             command: CommandPatch::default(),
    //         };
    // 
    //         //strategy.tick(&mut ctx);
    //         commands.insert(*robot_id, ctx.command.into());
    // 
    //     }
    //     //     let role = self.roles.get_mut(&robot_id).cloned();
    // 
    //     //
    //     //     strategy.tick(&ctx);
    //     //
    //     //     if let Some(command) = ctx.command {
    //     //         commands.insert(*robot_id, command);
    //     //     }
    //     // }
    // 
    //     commands
    // }
}