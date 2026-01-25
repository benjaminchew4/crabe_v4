use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;
use crabe_framework::data::input::InputSnapshot;
use crabe_framework::data::input::vision::VisionFrame;
use crabe_framework::data::world::EntitySnapshot;

pub struct InputProcessor {
    input_events: Receiver<InputEvent>,
}

impl InputProcessor {
    fn process(&mut self) -> InputSnapshot {
        let mut vision_frames = Vec::new();
        for input in self.input_events.try_iter() {
            match input {
                InputEvent::Vision(frame) => {
                    vision_frames.push(frame);
                }
            }
        }

        //vision_frames.sort_by(); // TODO
        InputSnapshot { vision_frames, gc_packet: vec![], feedback: Default::default() }
    }
}

pub enum InputEvent {
    Vision(VisionFrame),
}