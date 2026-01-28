pub mod decoder;
pub mod receiver;
pub mod transport;
mod mapping;
mod endpoint;

pub fn transport_loop(
    ctx: TransportContext,
    transport: Box<dyn Transport>,
    stop: Arc<AtomicBool>,
) {

}

pub struct TransportContext {
    source: TransportSource,
    tx: Sender<TransportInbound>,
    rx: Receiver<TransporOutbound>,
}

impl TransportContext {
    fn new() {

    }
}

pub struct TransportSystem {

}
