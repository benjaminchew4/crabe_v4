mod config;
mod task;
mod setup;
mod runtime;
mod pipeline;

use std::env;
use conf::Conf;
use crabe_input::InputCollector;
use setup::endpoints;
use crate::config::Config;
use crate::task::TaskQueue;
use figment::{Figment, providers::{Format, Toml, Env}};
use figment::value::Value;
use tracing_subscriber::FmtSubscriber;
use crabe_behavior::behaviors::composites::flow::Mode;
use crabe_framework::runnable::{CancelToken, Runnable};
use crate::config::endpoints::RuntimeMode;
use crate::setup::setup_runtime;

fn build_transports() {

}

struct CrabeSystem {
    input_collector: InputCollector,
}
fn main() {
    let log_subscriber = FmtSubscriber::new();
    tracing::subscriber::set_global_default(log_subscriber)
        .expect("setting tracing default failed");


    let mode: RuntimeMode = Figment::new()
        .merge(Env::prefixed("CRABE_"))
        .extract_inner("mode")
        .unwrap_or(RuntimeMode::Simulator);


    let fig = Figment::new()
        .merge(Toml::file("config/Base.toml").nested())
        .merge(Toml::file("config/Simulator.toml").nested())
        .merge(Toml::file("config/Real.toml").nested())
        .select(mode);

    let doc_content: Value = fig.extract().unwrap();

    let config = Config::conf_builder()
        .doc("files", &doc_content)
        .parse();

    let cancel = CancelToken::new();
    let mut runtime = setup_runtime(&config).expect("Error setting up runtime");
    runtime.run(cancel).expect("Error in thread");
}
