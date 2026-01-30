use crabe_framework::data::input::vision::VisionBall;
use crabe_framework::data::world::{Ball};
use crate::BallFrameView;
use crate::estimators::Estimator;

pub struct SimpleBallEstimator {

}

impl<'a> Estimator<Ball, BallObservation<'a>> for SimpleBallEstimator {
    fn update(&mut self, observation: BallObservation<'a>) {
        todo!()
    }

    fn estimate(&self) -> Ball {
        todo!()
    }
}

pub enum BallObservation<'a> {
    Vision(BallFrameView<'a>),
    //Tracker(TrackedBall)
}