use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

pub enum InputEvent {
    Vision(),
}

pub struct InputSnapshot {

}

pub struct TaskManager {
    handles: Vec<JoinHandle<()>>,
}

impl TaskManager {

}

pub struct InputProcessor {
    pub input_events: Receiver<InputEvent>
}

impl InputProcessor {
    fn process(&mut self) {

    }

    fn snapshot(&self) -> InputSnapshot {

    }
}