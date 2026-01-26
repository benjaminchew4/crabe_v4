struct Destination {
    channel: Sender<TransportEvent>,
    adapter: Box<dyn Adapter>,
}