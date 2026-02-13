use crate::config::endpoints::EndpointConfig;
use crate::task::TaskQueue;
use crabe_communication::endpoints::EndpointError;
use crabe_communication::endpoints::vision::VisionReceiver;
use crabe_communication::transports::udp::UdpTransport;
use crabe_input::InputEmitters;
use crabe_output::OutputReceivers;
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
    input: &InputEmitters,
    output: &OutputReceivers,
    spawn: &mut TaskQueue,
) -> Result<(), EndpointSetupError> {
    if cfg.enable_gc {
        let gc = todo!();
    }
    println!("Setting up simulator");
    let simulator =
        simulator::build_endpoint(&cfg.simulator_yellow.as_ref().unwrap(), &input, output)
            .await
            .map_err(|e| EndpointSetupError::new(Source::Simulator, e))?; // TODO: config team color
    spawn.add_task(simulator);
    let vision = vision::build_endpoint(&cfg.vision, &input)
        .map_err(|e| EndpointSetupError::new(Source::Vision, e))?;
    spawn.add_task(vision);

    Ok(())
}
