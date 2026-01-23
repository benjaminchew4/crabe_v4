use crabe_framework::data::world::Robot;

pub trait Estimator<T, O> {
    fn update(&mut self, observation: O, timestamp: Instant);
    fn estimate(&self);
}

pub trait RobotEstimator<T> = Estimator<Robot<T>, RobotObservation>;
pub trait BallEstimator = Estimator<Ball, VisionBall>;