use crate::config::Config;
use crate::control_loop::{ControlLoop, TICK_DURATION};
use crate::pipeline::Pipeline;
use crate::setup::endpoints::EndpointSetupError;
use crate::task::{RunningTasks, TaskQueue};
use crabe_behavior::engine::BehaviorEngine;
use crabe_communication::endpoints::EndpointError;
use crabe_filter::FilterChain;
use crabe_framework::data::world::{World, WorldConfig};
use crabe_framework::runnable::{CancellationToken, ThreadError};
use crabe_fusion::Fusion;
use std::io;
use std::thread::JoinHandle;
use std::time::Duration;
use tokio::runtime::Runtime;
use tracing::error;

mod behavior;
pub mod endpoints;
mod filters;
mod fusion;
mod web;
#[derive(Debug)]
pub enum SetupError {
    Endpoint(EndpointSetupError),
    Web(io::Error),
}

impl From<EndpointSetupError> for SetupError {
    fn from(err: EndpointSetupError) -> Self {
        SetupError::Endpoint(err)
    }
}

fn setup_pipeline(
    config: &Config,
    tasks: &mut TaskQueue,
    rt: &Runtime,
) -> Result<Pipeline, SetupError> {
    let (input_collector, input_emitters) = crabe_input::make_system();
    let (output_dispatcher, output_receivers) = crabe_output::make_system();
    rt.block_on(endpoints::setup(
        &config.endpoints,
        &config.common,
        &input_emitters,
        &output_receivers,
        tasks,
    ))?;
    rt.block_on(web::setup(&config.web, output_receivers.viewer_rx, tasks))?;

    let fusion = fusion::setup(&config.fusion, &config.common)?;
    let filter_chain = filters::setup(&config.filters, &config.common)?;
    let behavior = behavior::setup(&config.common)?;
    Ok(Pipeline {
        world: World::new(WorldConfig {
            keeper_id: config.keeper,
            team_color: config.common.team_color,
            change_side: config.change_side,
        }),
        input_collector,
        fusion,
        filter_chain,
        behavior,
        output_dispatcher,
        annotations: Default::default(),
    })
}

pub fn setup_control_loop(
    config: &Config,
    tasks: &mut TaskQueue,
    rt: &Runtime,
) -> Result<ControlLoop, SetupError> {
    let pipeline = setup_pipeline(config, tasks, rt)?;
    Ok(ControlLoop::new(pipeline, TICK_DURATION))
}

pub fn start_tasks(
    mut tasks: TaskQueue,
    runtime: Runtime,
    cancel: CancellationToken,
) -> JoinHandle<()> {
    let tasks: Vec<_> = tasks.pending.drain(..).collect();

    let running = RunningTasks::start_all(&runtime, tasks, cancel.clone());
    std::thread::spawn(move || {
        runtime.block_on(async {
            running.join_all(|e| error!("Task failed: {:?}", e)).await;
        })
    })
}
