mod estimator;

use std::collections::HashMap;
use crabe_framework::data::fusion::{FusionSnapshot, KinematicsSnapshot};
use crabe_framework::data::geometry::Geometry;
use crabe_framework::data::input::InputSnapshot;
use crabe_framework::data::input::vision::{VisionBall, VisionFrame, VisionFrameInfo, VisionRobot};
use crabe_framework::data::world::{AllyInfo, Ball, EnemyInfo, Robot, RobotKinematics, RobotMap, TeamColor, TeamRole};
use crate::estimator::ball::BallObservation;
use crate::estimator::Estimator;
use crate::estimator::robot::{RobotObservation, SimpleRobotEstimator};
type RobotEstimator =
Box<dyn for<'a> Estimator<RobotKinematics, RobotObservation<'a>> + Send>;

type BallEstimator =
Box<dyn for<'a> Estimator<Ball, BallObservation<'a>> + Send>;

struct BallFrameView<'a> {
    frame_info: &'a VisionFrameInfo,
    data: &'a VisionBall
}

struct RobotFrameView<'a> {
    frame_info: &'a VisionFrameInfo,
    data: &'a VisionRobot
}

fn iter_frame_balls<'a>(frames: impl IntoIterator<Item = &'a VisionFrame>) -> impl Iterator<Item = BallFrameView<'a>> {
    frames
        .into_iter()
        .flat_map(|frame| {
            frame.balls.iter().max_by(|b1, b2| b1.confidence.total_cmp(&b2.confidence))
                .map(|ball| BallFrameView {
                    frame_info: &frame.info,
                    data: ball,
                })
        })
}

fn iter_frame_robots<'a>(
    frames: impl IntoIterator<Item = &'a VisionFrame>,
    team_color: TeamColor) -> impl Iterator<Item = (u8, RobotFrameView<'a>)> {
    frames
        .into_iter()
        .flat_map(move |frame| {
            let robots = match team_color {
                TeamColor::Blue => &frame.blue_robots,
                TeamColor::Yellow => &frame.yellow_robots,
            };
            robots.iter().map(move |(id, robot)| (*id, RobotFrameView {
                frame_info: &frame.info,
                data: robot,
            }))
        })
}

pub struct Fusion {
    team_color: TeamColor,
    allies: HashMap<u8, RobotEstimator>,
    enemies: HashMap<u8, RobotEstimator>,
    ball: BallEstimator,

    new_ally: Box<dyn Fn(u8) -> RobotEstimator>,
    new_enemy: Box<dyn Fn(u8) -> RobotEstimator>,
}

impl Fusion {
    pub fn new(team_color: TeamColor, ball_estimator:
        impl for<'a> Estimator<Ball, BallObservation<'a>> + Send>,
    new_ally:  impl Fn(u8) -> RobotEstimator,
               new_enemy: impl Fn(u8) -> RobotEstimator,
    ) -> Self {
        Self {
            team_color,
            allies: Default::default(),
            enemies: Default::default(),
            ball: Box::new(()),
            new_ally,
            new_enemy,
        }
    }


    pub fn tick(&mut self, input: InputSnapshot) -> FusionSnapshot {

        self.update_from_vision(input.vision_frames);

        FusionSnapshot {
            kinematics: self.snapshot(),
            geometry: input.geometry,
        }
    }

    fn snapshot(&self) -> KinematicsSnapshot {
        KinematicsSnapshot {
            allies: self.allies.iter().map(|(id, estimator) | estimator.estimate().clone()).collect(),
            enemies: self.enemies.iter().map(|(id, estimator)| estimator.estimate().clone()).collect(),
            ball: self.ball.estimate(),
        }
    }

    fn update_from_vision<'a>(&mut self, frames: impl IntoIterator<Item = &'a VisionFrame>) {
        for &role in &[TeamRole::Allies, TeamRole::Enemies] {
            let team_color = self.team_color;

            let (estimators, maker) = match role {
                TeamRole::Allies => (&mut self.allies, self.new_ally),
                TeamRole::Enemies => (&mut self.enemies, self.new_enemy),
            };


            for (id, robot) in iter_frame_robots(&frames, team_color) {
                let estimator = estimators
                    .entry(id)
                    .or_insert_with(|| maker(id));
                estimator.update(RobotObservation::Vision(robot));
            }
        }

        for ball in iter_frame_balls(&frames) {
            self.ball.update(BallObservation::Vision(ball));
        }
    }
}