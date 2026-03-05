use crate::config::endpoints::SocketConfig;
use crabe_communication::endpoints::vision::VisionReceiver;
use crabe_communication::transports::udp_multicast::UdpMulticastTransport;
use crabe_input::InputEmitters;
use std::io;

pub fn build_endpoint(
    cfg: &SocketConfig,
    input: &InputEmitters,
) -> Result<VisionReceiver<UdpMulticastTransport>, io::Error> {
    let transport = UdpMulticastTransport::connect(cfg.ip, cfg.port)?;
    Ok(VisionReceiver::new(
        transport,
        input.frame_tx.clone(),
        input.geometry_tx.clone(),
    ))
}
