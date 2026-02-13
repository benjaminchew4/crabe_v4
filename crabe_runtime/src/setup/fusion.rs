use crate::config::Config;
use crate::config::common::CommonConfig;
use crate::config::fusion::FusionConfig;
use crate::setup::SetupError;
use crabe_framework::data::world::TeamColor;
use crabe_fusion::Fusion;
use crabe_fusion::estimators::ball::SimpleBallEstimator;
use crabe_fusion::estimators::robot::SimpleRobotEstimator;

pub fn setup(_config: &FusionConfig, common_config: &CommonConfig) -> Result<Fusion, SetupError> {
    let ball_estimator = SimpleBallEstimator::new();
    Ok(Fusion::new(
        common_config.team_color,
        Box::new(ball_estimator),
        |_id| Box::new(SimpleRobotEstimator::new()),
        |_id| Box::new(SimpleRobotEstimator::new()),
    ))
}
