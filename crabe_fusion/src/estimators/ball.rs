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
        match observation { 
            BallObservation::Vision(vision) => {
                self.latest_vision = Some(vision.data.clone());
            }
            
        }
        // TODO
    }

    fn estimate(&self) -> Option<Ball> {
        self.latest_vision.as_ref().map(|b| {
            Ball {
                position: b.position,
                timestamp: Default::default(), // TODO
                velocity: Default::default(),
                acceleration: Default::default(),
                possession: None, // TODO -> separate
                last_touch: None, // TODO -> separate
            }
        })
        
         // TODO
    }
}

pub enum BallObservation<'a> {
    Vision(BallFrameView<'a>),
    //Tracker(TrackedBall)
}