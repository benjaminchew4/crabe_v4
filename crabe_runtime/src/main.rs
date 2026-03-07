mod config;
mod control_loop;
mod pipeline;
mod setup;
mod state;
mod task;

use crate::config::Config;
use crate::config::endpoints::RuntimeMode;
use crate::setup::{setup_control_loop, start_tasks};
use crate::task::TaskQueue;
use conf::Conf;
use crabe_behavior::behaviors::composites::flow::Mode;
use crabe_framework::runnable::{CancellationToken, Runnable};
use crabe_input::InputCollector;
use figment::value::Value;
use figment::{
    Figment,
    providers::{Env, Format, Toml},
};
use setup::endpoints;
use std::env;
use tokio::runtime;
use tracing::info;
use tracing_subscriber::FmtSubscriber;

fn main() {
    let log_subscriber = FmtSubscriber::new();
    tracing::subscriber::set_global_default(log_subscriber)
        .expect("setting tracing default failed");
    let mode = env::var("PROFILE").unwrap_or("sim".to_string());

    let fig = Figment::new()
        .merge(Toml::file("config/Base.toml").nested())
        .merge(Toml::file("config/Simulator.toml").nested())
        .merge(Toml::file("config/Real.toml").nested())
        .select(mode);

    let doc_content: Value = fig.extract().unwrap();

    let config = Config::conf_builder().doc("files", &doc_content).parse();

    let cancel = CancellationToken::new();
    let mut tasks = TaskQueue::new();
    let runtime = runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Error setting up async runtime");
    let mut control_loop =
        setup_control_loop(&config, &mut tasks, &runtime).expect("Error setting up control loop");
    let handle = start_tasks(tasks, runtime, cancel.child_token());
    let cancel_control_loop = cancel.child_token();
    ctrlc::set_handler(move || {
        info!("Cancelled");
        cancel.cancel();
    })
    .expect("Error setting Ctrl-C handler");
    control_loop
        .run(cancel_control_loop)
        .expect("Control loop failed");
    handle.join().expect("Error joining task thread");
}
