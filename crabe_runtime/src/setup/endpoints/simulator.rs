use crate::config::endpoints::UdpConfig;
use crabe_communication::endpoints::simulator::Simulator;
use crabe_communication::endpoints::vision::VisionReceiver;
use crabe_communication::transports::Transport;
use crabe_communication::transports::udp::UdpTransport;
use crabe_communication::transports::udp_multicast::UdpMulticastTransport;
use crabe_input::InputEmitters;
use crabe_output::OutputReceivers;
use std::io;

pub async fn build_endpoint(
    cfg: &UdpConfig,
    input: &InputEmitters,
    output: &OutputReceivers,
) -> Result<Simulator<impl Transport>, io::Error> {
    let transport = UdpTransport::connect(cfg.ip, cfg.port).await?;
    Ok(Simulator::new(
        transport,
        output.command_rx.clone(),
        input.feedback_tx.clone(),
    ))
}
