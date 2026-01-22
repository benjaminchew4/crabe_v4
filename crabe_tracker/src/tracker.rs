use std::collections::HashMap;
use crabe_framework::data::world::{AllyInfo, EnemyInfo};
use crate::tracker::robot::RobotTracker;

mod robot;
mod ball;

pub const PACKET_BUFFER_SIZE: usize = 64;
pub struct TrackingState {
    pub allies: HashMap<u8, RobotTracker<AllyInfo>>,
    pub enemies: HashMap<u8, RobotTracker<EnemyInfo>>,
    pub ball: BallTracker,
}

impl TrackingState {
    pub fn snapshot(&self) -> EntitySnapshot {
        EntitySnapshot {
            allies: &self.allies.iter().map(|(id, tracker) | tracker.estimate().clone()),
            enemies: &self.enemies.iter().map(|(id, tracker)| tracker.estimate().clone()),
            ball: &self.ball.estimate(),
        }
    }

    pub fn update_from_frame(&mut self, frame: RawFrame) {
        for robot in frame.allies {
            let tracker = self.allies
                .entry(robot.id)
                .or_insert_with(RobotTracker::default);

            tracker.update(robot, now);
        }

        for robot in frame.enemies {
            let tracker = self.enemies
                .entry(robot.id)
                .or_insert_with(RobotTracker::default);

            tracker.update(robot, now);
        }

        if let Some(ball) = frame.ball {
            self.ball.update(ball, now);
        }
    }
}