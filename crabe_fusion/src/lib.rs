mod estimators;

use std::collections::HashMap;
use crabe_framework::data::fusion::{FusionSnapshot, KinematicsSnapshot};
use crabe_framework::data::geometry::Geometry;
use crabe_framework::data::input::InputSnapshot;
use crabe_framework::data::input::vision::{VisionBall, VisionFrame, VisionFrameInfo, VisionRobot};
use crabe_framework::data::world::{AllyInfo, Ball, EnemyInfo, Robot, RobotKinematics, RobotMap, TeamColor, TeamRole};
use crate::estimators::ball::BallObservation;
use crate::estimators::Estimator;
use crate::estimators::robot::{RobotObservation, SimpleRobotEstimator};
type RobotEstimator =
Box<dyn for<'a> Estimator<RobotKinematics, RobotObservation<'a>> + Send>;

type BallEstimator =
Box<dyn for<'a> Estimator<Option<Ball>, BallObservation<'a>> + Send>;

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
    team_color: TeamColor) -> impl Iterator<Item = RobotFrameView<'a>> {
    frames
        .into_iter()
        .flat_map(move |frame| {
            let robots = match team_color {
                TeamColor::Blue => &frame.blue_robots,
                TeamColor::Yellow => &frame.yellow_robots,
            };
            robots.iter().map(move |robot| RobotFrameView {
                frame_info: &frame.info,
                data: robot,
            })
        })
}

pub struct Fusion {
    team_color: TeamColor,
    allies: HashMap<u8, RobotEstimator>,
    enemies: HashMap<u8, RobotEstimator>,
    ball: BallEstimator,
    new_ally: Box<dyn Fn(u8) -> RobotEstimator + Send>,
    new_enemy: Box<dyn Fn(u8) -> RobotEstimator + Send>,
}

impl Fusion {
    pub fn new(
        team_color: TeamColor,
        ball_estimator: BallEstimator,
        new_ally:  impl Fn(u8) -> RobotEstimator + 'static + Send,
        new_enemy: impl Fn(u8) -> RobotEstimator + 'static + Send,
    ) -> Self {
        Self {
            team_color,
            allies: Default::default(),
            enemies: Default::default(),
            ball: ball_estimator,
            new_ally: Box::new(new_ally),
            new_enemy: Box::new(new_enemy),
        }
    }


    pub fn tick(&mut self, input: InputSnapshot) -> FusionSnapshot {
        self.update_from_vision(&input.vision_frames);

        FusionSnapshot {
            kinematics: self.snapshot(),
            geometry: input.geometry,
        }
    }

    fn snapshot(&self) -> KinematicsSnapshot {
        KinematicsSnapshot {
            allies: self.allies.iter().map(|(id, estimator) | (*id, estimator.estimate().clone())).collect(),
            enemies: self.enemies.iter().map(|(id, estimator)| (*id, estimator.estimate().clone())).collect(),
            ball: self.ball.estimate(),
        }
    }

    fn update_from_vision<'a>(&mut self, frames: &[VisionFrame]) {
        for role in TeamRole::all() {
            let team_color = self.team_color;

            let (estimators, maker) = match role {
                TeamRole::Allies => (&mut self.allies, &self.new_ally),
                TeamRole::Enemies => (&mut self.enemies, &self.new_enemy),
            };


            for robot in iter_frame_robots(frames, team_color) {
                let estimator = estimators
                    .entry(robot.data.id)
                    .or_insert_with(|| maker(robot.data.id));
                estimator.update(RobotObservation::Vision(robot));
            }
        }

        for ball in iter_frame_balls(frames) {
            self.ball.update(BallObservation::Vision(ball));
        }
    }
}