use crate::config::common::CommonConfig;
use crate::setup::SetupError;
use crabe_behavior::assignment::GreedyAssigner;
use crabe_behavior::engine::BehaviorEngine;
use crabe_behavior::managers::simple::SimpleManager;

pub fn setup(common_config: &CommonConfig) -> Result<BehaviorEngine, SetupError> {
    let manager = SimpleManager::new(GreedyAssigner);
    Ok(BehaviorEngine::new(Box::new(manager)))
}
