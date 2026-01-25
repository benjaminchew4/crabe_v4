use crabe_framework::data::input::vision::VisionBall;
use crabe_framework::data::world::{Ball};
use crate::estimator::Estimator;

pub trait BallEstimator = Estimator<Ball, VisionBall>;

pub struct SimpleBallEstimator {

}

impl SimpleBallEstimator {
}

pub enum BallObservation {
    Vision(VisionBall),
    //Tracker(TrackedBall)
}