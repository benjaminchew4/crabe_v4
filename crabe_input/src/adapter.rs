trait InputAdapter {
    fn process_bytes(&self, bytes: &[u8]) -> Option<Vec<InputEvent>>;
}

struct InputSystem {
    rx: Receiver<TransportEvent>,
    tx: Sender<InputEvent>,
    adapter: HashMap<Endpoint, Box<dyn InputAdapter>>,
}

impl System for InputSystem {
    fn start(&mut self) {
        while !stop.load(Ordering::Relaxed) {
            for event in rx.iter() {
                let adapter = adapter.get(event.source);
                let events = adapter.process_bytes(event);
                if let Some(events) = events {
                    for event in events {
                        tx.send(event).unwrap();
                    }
                }
            }
        }
    }

    fn shutdown(&mut self) {
        stop.store(true, Ordering::Relaxed);
    }
}

struct SslVisionAdapter {

}

impl SslVisionAdapter {

}

struct AdapterMap {

}