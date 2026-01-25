trait Adapter {
    fn process_bytes(&self, bytes: &[u8], source: Source) -> Option<Vec<InputEvent>>;
}


pub fn decode_and_dispatch_loop(
    rx: Receiver<TransportEvent>,
    tx: Receiver<InputEvent>,
    adapter: HashMap<InputSource, Box<dyn Adapter>>,
    stop: Arc<AtomicBool>,
) {
    while !stop.load(Ordering::Relaxed) {
        for event in rx.iter() {
            let events = adapter.process_bytes(event, tx.clone());
            if let Some(events) = events {
                for event in events {
                    tx.send(event).unwrap();
                }
            }
        }
    }
}

struct SslVisionAdapter {

}

impl SslVisionAdapter {

}

struct AdapterMap {

}