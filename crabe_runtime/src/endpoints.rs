use std::io;
use crabe_communication::endpoints::EndpointError;
use crabe_communication::endpoints::vision::VisionReceiver;
use crabe_communication::transports::udp::UdpTransport;
use crabe_input::InputEmitters;
use crate::config::endpoint::EndpointConfig;
use crate::task::TaskQueue;
use crate::task_manager::SpawnQueue;
pub mod vision;
fn setup(cfg: EndpointConfig,
         input: &InputEmitters,
         spawn: &mut TaskQueue) -> Result<(), io::Error> {
    if cfg.enable_gc {
        let gc = unimplemented!();
    }

    spawn.add_task(vision::setup(cfg.active_vision(), &input)?);
    

    Ok(())
}
