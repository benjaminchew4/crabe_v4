use std::io;
use crabe_communication::endpoints::EndpointError;
use crabe_communication::endpoints::vision::VisionReceiver;
use crabe_communication::transports::udp::UdpTransport;
use crabe_input::InputEmitters;
use crabe_output::OutputReceivers;
use crate::config::endpoints::EndpointConfig;
use crate::task::TaskQueue;
pub mod vision;
pub fn setup(cfg: &EndpointConfig,
         input: &InputEmitters,
         output: &OutputReceivers,
         spawn: &mut TaskQueue) -> Result<(), io::Error> {
    if cfg.enable_gc {
        let gc = todo!();
    }

    let vision = vision::build_endpoint(&cfg.vision, &input)?;
    spawn.add_task(vision);


    Ok(())
}
