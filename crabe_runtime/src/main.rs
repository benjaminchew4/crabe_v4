mod config;
mod task;
mod setup;
mod runtime;
mod pipeline;

use crabe_input::InputCollector;
use setup::endpoints;
use crate::config::Config;
use crate::task::TaskQueue;

fn build_transports() {

}

struct CrabeSystem {
    input_collector: InputCollector,
}
fn main() {
    println!("Hello, world!");
}
