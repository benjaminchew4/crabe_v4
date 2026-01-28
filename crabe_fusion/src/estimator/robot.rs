use std::time::Instant;
use crabe_framework::data::input::vision::VisionRobot;
use crabe_framework::data::output::CommandMap;
use crabe_framework::data::world::{Robot, RobotKinematics};
use crabe_input::vision::VisionRobot;
use crate::estimator::Estimator;
use crate::RobotFrameView;

//pub trait RobotEstimator = Estimator<RobotKinematics, RobotObservation>;

pub enum RobotObservation<'a> {
    Vision(RobotFrameView<'a>),
    // Tracked(TrackedRobot)
    // Odometry
}

#[derive(Default)]
pub struct SimpleRobotEstimator;
impl<'a> Estimator<RobotKinematics, RobotObservation<'a>> for SimpleRobotEstimator {
    fn update(&mut self, observation: RobotObservation) {
        todo!()
    }

    fn estimate(&self) {
        todo!()
    }
}