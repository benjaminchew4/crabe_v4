pub enum TransportSource {
    Vision,
    GameController,
    Simulation
}

pub enum TransportDestination {
    Simulation,
    Real
}

pub struct TransportInbound {
    source: TransportSource,
    payload: Vec<u8>
}

pub struct TransportOutbound {
    destination: TransportDestination,
    payload: Vec<u8>
}

pub struct SimpleEndpoint {
    transport: Box<dyn Transport>,
    input_adapter: Option<Box<dyn InputAdapter>>,
    output_adapter: Option<Box<dyn OutputAdapter>>,
    tx: Sender<InputEvent>,
    rx: Receiver<OutputEvent>,
}

impl SimpleEndpoint {

}