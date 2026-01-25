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