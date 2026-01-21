use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

pub struct VisionData {

}

pub enum InputEvent {
    Vision
}

pub struct RawInput {

}

impl RawInput {
    pub fn update(&mut self, rx: Receiver<InputEvent>) {

    }
}

pub struct IoTaskManager {
    handles: Vec<JoinHandle<()>>,
}

