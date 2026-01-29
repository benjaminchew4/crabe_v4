mod endpoint;
mod config;
mod task_manager;

use std::thread::JoinHandle;
use crabe_framework::runnable::ThreadError;

fn build_transports() {

}

pub struct ThreadGroup {
    handles: Vec<JoinHandle<ThreadError>>,
}

fn setup_inputs() {
    
}


fn main() {
    println!("Hello, world!");
}
