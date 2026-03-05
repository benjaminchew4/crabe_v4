use arc_swap::ArcSwap;
use crabe_framework::data::output::{CommandMap, OutputBatch};
use crabe_framework::data::world::World;
use crabe_framework::data::world::WorldSnapshot;
use flume::{Receiver, Sender};
use std::process::Command;
use std::sync::Arc;

#[derive(Debug)]
pub struct OutputDispatcher {
    control_tx: Sender<CommandMap>,
    viewer_tx: Sender<WorldSnapshot>,
}

impl OutputDispatcher {
    pub fn dispatch(&self, batch: OutputBatch) {
        self.control_tx
            .send(batch.commands)
            .expect("Failed to dispatch commands"); // TODO: result?
        self.viewer_tx
            .send(batch.world_snapshot)
            .expect("Failed to dispatch to viewer")
    }
}

pub struct OutputReceivers {
    pub viewer_rx: Receiver<WorldSnapshot>,
    pub control_rx: Receiver<CommandMap>,
}

pub fn make_system() -> (OutputDispatcher, OutputReceivers) {
    let (viewer_tx, viewer_rx) = flume::unbounded(); // TODO: bounded
    let (control_tx, control_rx) = flume::unbounded();

    (
        OutputDispatcher {
            control_tx,
            viewer_tx,
        },
        OutputReceivers {
            control_rx,
            viewer_rx,
        },
    )
}
