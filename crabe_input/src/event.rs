use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;
use crabe_framework::data::world::EntitySnapshot;
use crate::vision::{VisionFrame, VisionGeometry};

pub enum InputEvent {
    Vision(VisionFrame),
}

pub struct InputSnapshot {
    vision_frames: Vec<VisionFrame>
}

pub struct TaskManager {
    handles: Vec<JoinHandle<()>>,
}

impl TaskManager {

}

pub struct InputProcessor {
    pub input_events: Receiver<InputEvent>,
}

impl InputProcessor {
    fn process(&mut self) -> InputSnapshot {
        let vision_frames = Vec::new();
        for input in self.input_events.try_iter() {
            match input { 
                InputEvent::Vision(frame) => {
                    vision_frames.push(frame);
                }
            }
        }
        
        vision_frames.sort_by(); // TODO
        InputSnapshot { vision_frames }
    }
}