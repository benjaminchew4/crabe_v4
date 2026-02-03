use std::time::Instant;
use crabe_framework::data::input::vision::{VisionFrame, VisionRobot};
use crabe_framework::data::output::CommandMap;
use crabe_framework::data::world::{Pose, Robot, RobotKinematics};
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
pub struct SimpleRobotEstimator {
    latest_vision: Option<VisionRobot>,
    //latest_tracker: Option<TrackerRobot>,
}

impl SimpleRobotEstimator {
    pub fn new() -> Self {
        info!("creating estimator");
        Self {
            latest_vision: None,
        }
    }
}

impl<'a> Estimator<RobotKinematics, RobotObservation<'a>> for SimpleRobotEstimator {
    fn update(&mut self, observation: RobotObservation) {
        info!("{:?}", observation);

        match observation {
            RobotObservation::Vision(robot) => {
                self.latest_vision = Some(robot.data.clone())
            }

        }
        // TODO
    }

    fn estimate(&self) -> RobotKinematics {
        info!("estimating");
        RobotKinematics {
            pose: self.latest_vision.as_ref().map(|v| {
                Pose {
                    orientation: v.orientation,
                    position: v.position,
                }
            }).unwrap_or_default(),
            velocity: Default::default(), // TODO
            acceleration: Default::default(), // TODO
        };

        RobotKinematics::default() // TODO
    }
}