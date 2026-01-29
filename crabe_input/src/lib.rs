use std::sync::mpsc::Receiver;
use crabe_framework::data::geometry::Geometry;
use crabe_framework::data::input::InputSnapshot;
use crabe_framework::data::input::vision::VisionFrame;

pub struct InputCollector {
    frame_rx: Receiver<VisionFrame>,
    geometry_rx: Receiver<Geometry>,
}

impl InputCollector {
    pub fn process(&mut self) -> InputSnapshot {
        InputSnapshot {
            vision_frames: self.frame_rx
                .try_iter() // TODO sort
                .collect(),
            geometry: self.geometry_rx.try_iter().last(),
            gc_packet: vec![],
            feedback: Default::default()
        }
    }
}