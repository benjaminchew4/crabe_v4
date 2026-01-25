pub mod decoder;
pub mod receiver;
pub mod transport;

pub fn transceiver(
    source: TransportSource,
    tx: Sender<TransportOutEvent>,
    rx: Receiver<TransportInEvent>,
    transport: Box<dyn Transport>) {

}