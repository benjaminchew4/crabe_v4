use std::io;
use crabe_communication::endpoint::EndpointError;
use crabe_communication::endpoint::vision::VisionReceiver;
use crabe_communication::transport::udp::UdpTransport;
use crabe_input::InputProducer;
use crate::config::endpoint::EndpointConfig;
use crate::task_manager::SpawnQueue;
fn setup_endpoints(cfg: EndpointConfig,
                   input_producer: InputProducer,
                   spawn_queue: &mut SpawnQueue) -> Result<(), io::Error> {
    if cfg.enable_gc {
        let gc = unimplemented!();
    }

    let vision_cfg = cfg.active_vision();
    let vision_udp = UdpTransport::connect_multicast(vision_cfg.ip, vision_cfg.port)?;
    let vision = VisionReceiver::new(vision_udp, input_producer.frame_tx, input_producer.geometry_tx);



    Ok(())
}
