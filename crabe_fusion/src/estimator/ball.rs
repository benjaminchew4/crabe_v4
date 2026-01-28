use crabe_framework::data::input::vision::VisionBall;
use crabe_framework::data::world::{Ball};
use crate::BallFrameView;
use crate::estimator::Estimator;

pub trait BallEstimator<'a> = Estimator<Ball, BallFrameView>;

pub struct SimpleBallEstimator {

}

impl<'a> Estimator<Ball, BallObservation<'a>> for SimpleBallEstimator {
    fn update(&mut self, observation: BallObservation<'a>) {
        todo!()
    }

    fn estimate(&self) {
        todo!()
    }
}

pub enum BallObservation<'a> {
    Vision(BallFrameView<'a>),
    //Tracker(TrackedBall)
}