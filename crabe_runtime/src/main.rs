mod endpoints;
mod config;
mod task_manager;
mod task;

use std::thread::JoinHandle;
use crabe_framework::runnable::ThreadError;

fn build_transports() {

}

pub struct ThreadGroup {
    handles: Vec<JoinHandle<ThreadError>>,
}


fn main() {
    println!("Hello, world!");
}
