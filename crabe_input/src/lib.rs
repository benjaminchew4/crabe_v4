use crabe_framework::data::geometry::Geometry;
use crabe_framework::data::input::InputSnapshot;
use crabe_framework::data::input::vision::{VisionFrame, VisionGeometry};
use crabe_framework::data::output::FeedbackMap;
use flume::{Receiver, Sender};

#[derive(Debug)]
pub struct InputCollector {
    frame_rx: Receiver<VisionFrame>,
    geometry_rx: Receiver<VisionGeometry>,
    feedback_rx: Receiver<FeedbackMap>,
}

#[derive(Debug)]
pub struct InputEmitters {
    pub frame_tx: Sender<VisionFrame>,
    pub geometry_tx: Sender<VisionGeometry>,
    pub feedback_tx: Sender<FeedbackMap>,
}

impl InputCollector {
    pub fn process(&self) -> InputSnapshot {
        InputSnapshot {
            vision_frames: self
                .frame_rx
                .try_iter() // TODO sort
                .collect(),
            geometry: self.geometry_rx.try_iter().last(),
            referee: vec![],
            feedback: Default::default(),
        }
    }
}

pub fn make_system() -> (InputCollector, InputEmitters) {
    let (frame_tx, frame_rx) = flume::unbounded(); // TODO: bounded
    let (geometry_tx, geometry_rx) = flume::unbounded();
    let (feedback_tx, feedback_rx) = flume::unbounded();

    (
        InputCollector {
            frame_rx,
            geometry_rx,
            feedback_rx,
        },
        InputEmitters {
            frame_tx,
            geometry_tx,
            feedback_tx,
        },
    )
}
