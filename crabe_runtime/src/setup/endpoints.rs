use crate::config::endpoints::EndpointConfig;
use crate::task::TaskQueue;
use crabe_input::InputEmitters;
use crabe_output::OutputReceivers;
use crate::config::common::CommonConfig;
use crabe_framework::data::world::TeamColor;
use std::io;
mod simulator;
mod vision;

#[derive(Debug, Clone)]
pub enum Source {
    Vision,
    Simulator,
}

#[derive(Debug)]
pub struct EndpointSetupError {
    pub source: Source,
    pub io: io::Error,
}

impl EndpointSetupError {
    pub fn new(source: Source, io: io::Error) -> EndpointSetupError {
        EndpointSetupError { source, io }
    }
}

pub async fn setup(
    cfg: &EndpointConfig,
    common_cfg: &CommonConfig,
    input: &InputEmitters,
    output: &OutputReceivers,
    spawn: &mut TaskQueue,
) -> Result<(), EndpointSetupError> {
    if cfg.enable_gc {
        let gc = todo!();
    }
    println!("Setting up simulator");
    let sim_endpoint = match common_cfg.team_color {
        TeamColor::Yellow => &cfg.simulator_yellow,
        TeamColor::Blue => &cfg.simulator_blue
    };

    let simulator =
        simulator::build_endpoint(&sim_endpoint.as_ref().expect(&format!("{:?} Simulator config not defined", common_cfg.team_color)), &input, output)
            .await
            .map_err(|e| EndpointSetupError::new(Source::Simulator, e))?;
    spawn.register(simulator);
    let vision = vision::build_endpoint(&cfg.vision, &input)
        .map_err(|e| EndpointSetupError::new(Source::Vision, e))?;
    spawn.register(vision);

    Ok(())
}
