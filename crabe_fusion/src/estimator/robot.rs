use crabe_framework::data::output::CommandMap;
use crabe_framework::data::world::{Robot, RobotKinematics};
use crabe_input::vision::VisionRobot;
use crate::estimator::Estimator;

pub trait RobotEstimator = Estimator<RobotKinematics, RobotObservation>;

pub enum RobotObservation {
    Vision(VisionRobot),
    // Tracked(TrackedRobot)
    // Odometry
}

struct SimpleRobotEstimator;