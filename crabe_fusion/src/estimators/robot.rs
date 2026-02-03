use std::time::Instant;
use crabe_framework::data::input::vision::VisionRobot;
use crabe_framework::data::output::CommandMap;
use crabe_framework::data::world::{Robot, RobotKinematics};
use tracing::info;
use crate::estimators::Estimator;
use crate::RobotFrameView;

//pub trait RobotEstimator = Estimator<RobotKinematics, RobotObservation>;

#[derive(Debug)]
pub enum RobotObservation<'a> {
    Vision(RobotFrameView<'a>),
    // Tracked(TrackedRobot)
    // Odometry
}

#[derive(Default, Debug)]
pub struct SimpleRobotEstimator;

impl SimpleRobotEstimator {
    pub fn new() -> Self {
        info!("creating estimator");
        Self
    }
}

impl<'a> Estimator<RobotKinematics, RobotObservation<'a>> for SimpleRobotEstimator {
    fn update(&mut self, observation: RobotObservation) {
        info!("{:?}", observation);
        // TODO
    }

    fn estimate(&self) -> RobotKinematics {
        info!("estimating");


        RobotKinematics::default() // TODO
    }
}