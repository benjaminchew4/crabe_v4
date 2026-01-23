use std::collections::HashMap;
use crabe_framework::data::world::{AllyInfo, EnemyInfo, Robot};

pub type RobotTracker<T> = Tracker<Robot<T>, RobotObservation>;
pub type BallTracker = Tracker<Ball, VisionBall>;

pub const PACKET_BUFFER_SIZE: usize = 64;
// TODO: name
pub struct Fusion {
    pub allies: HashMap<u8, Box<dyn Estimator<Robot<AllyInfo>, RobotObservation>>>,
    pub enemies: HashMap<u8, Box<dyn Estimator<Robot<EnemyInfo>, RobotObservation>>>,
    pub ball: HashMap<u8, Box<dyn Estimator<Ball, VisionBall>>>,
    pub pending_geometry: Option<Geometry>
}




// TODO: frame buffer -> sort

impl Fusion {
    pub fn tick(&mut self, input: InputSnapshot) -> WorldSnapshot {
        for vision_frame in input.vision_frames {
            self.update_from_vision(input.vision_frame);
        }
        self.snapshot()
    }

    fn snapshot(&mut self) -> WorldSnapshot {
        WorldSnapshot {
            allies: &self.allies.iter().map(|(id, estimator) | estimator.estimate().clone()).collect(),
            enemies: &self.enemies.iter().map(|(id, estimator)| estimator.estimate().clone()).collect(),
            ball: &self.ball.estimate(),
            geometry: self.pending_geometry.take()
        }
    }

    fn update_from_vision(&mut self, frame: VisionFrame) {
        for robot in frame.allies {
            let tracker = self.allies
                .entry(robot.id)
                .or_insert_with(RobotTracker::default);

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