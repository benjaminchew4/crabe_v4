mod estimator;

use std::collections::HashMap;
use crabe_framework::data::geometry::Geometry;
use crabe_framework::data::input::InputSnapshot;
use crabe_framework::data::world::{AllyInfo, Ball, EnemyInfo, Robot, RobotKinematics, RobotMap};
use estimator::robot::RobotEstimator;
use estimator::ball::BallEstimator;

pub const PACKET_BUFFER_SIZE: usize = 64;
pub struct Fusion {
    pub allies: HashMap<u8, Box<dyn RobotEstimator>>,
    pub enemies: HashMap<u8, Box<dyn RobotEstimator>>,
    pub ball: Box<dyn BallEstimator>,
    pub pending_geometry: Option<Geometry>
}

impl Fusion {
    pub fn tick(&mut self, input: InputSnapshot) -> FusionOutput {
        for vision_frame in input.vision_frames {
            self.update_from_vision(vision_frame);
        }

        FusionOutput {
            kinematics: self.snapshot(),
            geometry: self.pending_geometry.take(),
        }
    }

    fn make_robot_estimator(&self) -> Box<dyn RobotEstimator> {
        return Box::new()
    }

    fn make_ball_estimator(&self) -> Box<dyn BallEstimator> {

    }

    fn snapshot(&self) -> KinematicsSnapshot {
        KinematicsSnapshot {
            allies: self.allies.iter().map(|(id, estimator) | estimator.estimate().clone()).collect(),
            enemies: self.enemies.iter().map(|(id, estimator)| estimator.estimate().clone()).collect(),
            ball: self.ball.estimate(),
        }
    }

    fn update_from_vision(&mut self, frame: VisionFrame) {
        for robot in frame.allies {
            let tracker = self.allies
                .entry(robot.id)
                .or_insert_with(RobotTracker::default); // TODO: select estimator from config

            tracker.update(RobotObservation::Vision(robot), timestamp);
        }

        for robot in frame.enemies {
            let tracker = self.enemies
                .entry(robot.id)
                .or_insert_with(RobotTracker::default);

            tracker.update(RobotObservation::Vision(robot), timestamp);
        }

        if let Some(ball) = frame.ball {
            self.ball.update(ball, timestamp);
        }

        if let Some(geometry) = frame.geometry {
            self.pending_geometry = Some(geometry);
        }
    }
}