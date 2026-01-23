
use std::time::Instant;
use crabe_framework::data::world::Robot;
pub mod ball;
pub mod robot;
pub trait Estimator<T, O> {
    fn update(&mut self, observation: O, timestamp: Instant);
    fn estimate(&self);
}

pub struct TrackedBall;

pub trait RobotEstimator = Estimator<TrackedRobot, RobotObservation>;
pub trait BallEstimator = Estimator<TrackedBall, BallObservation>;