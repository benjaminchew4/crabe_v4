use std::sync::mpsc::{Receiver, Sender};
use crabe_framework::data::geometry::Geometry;
use crabe_framework::data::input::InputSnapshot;
use crabe_framework::data::input::vision::VisionFrame;

pub struct InputCollector {
    frame_rx: Receiver<VisionFrame>,
    geometry_rx: Receiver<Geometry>,
}

pub struct InputProducer {
    frame_tx: Sender<VisionFrame>,
    geometry_tx: Sender<Geometry>,
}

impl InputCollector {
    pub fn process(&self) -> InputSnapshot {
        InputSnapshot {
            vision_frames: self.frame_rx
                .try_iter() // TODO sort
                .collect(),
            geometry: self.geometry_rx.try_iter().last(),
            referee: vec![],
            feedback: Default::default()
        }
    }
}

pub fn make_system() -> (InputCollector, InputProducer) {
    let (frame_tx, frame_rx) = std::sync::mpsc::channel();
    let (geometry_tx, geometry_rx) = std::sync::mpsc::channel();

    (
        InputCollector {
            frame_rx,
            geometry_rx,
        },
        InputProducer {
            frame_tx,
            geometry_tx
    })
}