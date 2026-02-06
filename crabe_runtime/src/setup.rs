use std::time::Duration;
use crabe_behavior::engine::BehaviorEngine;
use crabe_filter::FilterChain;
use crabe_framework::data::world::{World, WorldConfig};
use crabe_fusion::Fusion;
use crate::config::Config;
use crate::pipeline::Pipeline;
use crate::runtime::{Runtime, TICK_DURATION};
use crate::task::TaskQueue;


pub mod endpoints;
mod fusion;
mod behavior;
mod filters;

#[derive(Debug)]
pub enum SetupError {
    IO(std::io::Error),
}

impl From<std::io::Error> for SetupError {
    fn from(err: std::io::Error) -> Self {
        SetupError::IO(err)
    }
}

pub fn setup_runtime(config: &Config) -> Result<Runtime, SetupError> {
    let async_rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build().expect("Error setting up async runtime");
    let mut tasks = TaskQueue::new();
    let (input_collector, input_emitters) = crabe_input::make_system();
    let (output_dispatcher, output_receivers) = crabe_output::make_system();
    async_rt.block_on(async { endpoints::setup(&config.endpoints, &input_emitters, &output_receivers, &mut tasks)})?;
    let fusion = fusion::setup(&config.fusion, &config.common)?;
    let filter_chain = filters::setup(&config.filters, &config.common)?;
    let behavior = behavior::setup(&config.common)?;
    Ok(Runtime {
        async_rt,
        tasks,
        pipeline: Pipeline {
            world: World::new(WorldConfig {
                team_color: config.common.team_color,
                change_side: config.change_side,
            }),
            input_collector,
            fusion,
            filter_chain,
            behavior,
            output_dispatcher,
        }, // TODO: builder
        tick_duration: TICK_DURATION,
    })
}
