trait OutputAdapter {
    fn encode(&self, msg: &OutputEvent) -> Option<Vec<u8>>;
}

struct OutputSystem {
    rx: Receiver<OutputEvent>,
    destinations: HashMap<Endpoint, Destination>,
}

enum OutputEvent {
    Command(Command),
    World(World),
}

enum OutputType {
    Command,
    World,
}

impl System for OutputSystem {
    fn start(&mut self) {
        for event in self.rx.try_iter() {

        }
    }
}