use crabe_framework::data::input::vision::VisionBall;
use crabe_framework::data::world::{Ball};
use crate::BallFrameView;
use crate::estimators::Estimator;

#[derive(Debug)]
pub struct SimpleBallEstimator {
    latest_vision: Option<VisionBall>
}

impl SimpleBallEstimator {
    pub fn new() -> Self {
        Self {
            latest_vision: None
        }
    }
}

impl<'a> Estimator<Option<Ball>, BallObservation<'a>> for SimpleBallEstimator {
    fn update(&mut self, observation: BallObservation<'a>) {

        // TODO
    }

    fn estimate(&self) -> Option<Ball> {
        None // TODO
    }
}

pub enum BallObservation<'a> {
    Vision(BallFrameView<'a>),
    //Tracker(TrackedBall)
}