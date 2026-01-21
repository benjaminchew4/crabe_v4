use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

pub enum InputEvent {
    Vision
}

pub struct InputSnapshot {

}

pub struct TaskManager {
    handles: Vec<JoinHandle<()>>,
}

impl TaskManager {

}



pub struct InputComponent {
    pub input_events: Receiver<InputEvent>
}