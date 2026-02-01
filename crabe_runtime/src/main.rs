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
use crabe_behavior::behaviors::composites::flow::Mode;
use crate::config::endpoints::RuntimeMode;
use crate::setup::setup_runtime;

fn build_transports() {

}

struct CrabeSystem {
    input_collector: InputCollector,
}
fn main() {
    let mode: RuntimeMode = Figment::new()
        .merge(Env::prefixed("CRABE_"))
        .extract_inner("mode")
        .unwrap_or(RuntimeMode::Simulator);


    let fig = Figment::new()
        .merge(Toml::file("config\\Base.toml").nested())
        .merge(Toml::file("config\\Simulator.toml").nested())
        .merge(Toml::file("config\\Real.toml").nested())
        .select(mode);

    let doc_content: Value = fig.extract().unwrap();

    let config = Config::conf_builder()
        .doc("files", &doc_content)
        .parse();

    let runtime = setup_runtime(&config);
}
