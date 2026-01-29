use std::thread::JoinHandle;
use crabe_framework::runnable::Runnable;

pub type SpawnQueue = Vec<Box<dyn Runnable>>;