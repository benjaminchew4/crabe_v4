use crate::config::endpoints::SocketConfig;
use crabe_communication::endpoints::simulator::Simulator;
use crabe_communication::transports::Transport;
use crabe_communication::transports::udp::UdpTransport;
use crabe_input::InputEmitters;
use crabe_output::OutputReceivers;
use std::io;

pub async fn build_endpoint(
    cfg: &SocketConfig,
    input: &InputEmitters,
    output: &OutputReceivers,
) -> Result<Simulator<impl Transport>, io::Error> {
    let transport = UdpTransport::connect(cfg.ip, cfg.port).await?;
    Ok(Simulator::new(
        transport,
        output.control_rx.clone(),
        input.feedback_tx.clone(),
    ))
}
