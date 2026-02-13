use crabe_framework::data::output::{CommandMap, OutputBatch};
use crabe_framework::data::world::World;
use flume::{Receiver, Sender};
use std::process::Command;

#[derive(Debug)]
pub struct OutputDispatcher {
    command_tx: Sender<CommandMap>,
}

impl OutputDispatcher {
    pub fn dispatch(&self, batch: OutputBatch) {
        self.command_tx
            .send(batch.commands)
            .expect("Failed to dispatch commands");
    }
}

pub struct OutputReceivers {
    pub command_rx: Receiver<CommandMap>,
}

pub fn make_system() -> (OutputDispatcher, OutputReceivers) {
    let (command_tx, command_rx) = flume::unbounded();
    (
        OutputDispatcher { command_tx },
        OutputReceivers { command_rx },
    )
}
