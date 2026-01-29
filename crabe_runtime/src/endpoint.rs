use crabe_input::InputProducer;
use crate::config::endpoint::EndpointConfig;
use crate::task_manager::SpawnQueue;
fn setup_endpoints(cfg: EndpointConfig,
                   input_producer: InputProducer,
                   spawn_queue: &mut SpawnQueue) {
    if cfg.enable_gc {
        let gc = unimplemented!();
    }

    let vision_cfg = cfg.active_vision();
}