use std::io;
use crabe_communication::endpoints::vision::VisionReceiver;
use crabe_communication::transports::udp::UdpTransport;
use crabe_framework::runnable::Runnable;
use crabe_input::InputEmitters;
use crate::config::endpoints::UdpConfig;

pub fn build_endpoint(cfg: &UdpConfig, input: &InputEmitters) -> Result<impl Runnable, io::Error> {
    let transport = UdpTransport::connect_multicast(cfg.ip, cfg.port)?;
    Ok(
        VisionReceiver::new(transport, input.frame_tx.clone(), input.geometry_tx.clone())
    )
}