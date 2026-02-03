use std::process::Command;
use std::sync::mpsc::Sender;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use crabe_framework::data::output::{CommandMap, OutputBatch};
use crabe_framework::data::world::World;

#[derive(Debug)]
pub struct OutputDispatcher {
    command_tx: Sender<CommandMap>
}

impl OutputDispatcher {
    pub fn dispatch(&self, batch: OutputBatch) {
        self.command_tx.send(batch.commands);
    }
}

pub struct OutputReceivers {
    pub command_rx: Receiver<CommandMap>,
}


pub fn make_system() -> (OutputDispatcher, OutputReceivers) {
    let (command_tx, command_rx) = mpsc::channel();
    (OutputDispatcher {
        command_tx
    },

    OutputReceivers {
        command_rx
    })
}