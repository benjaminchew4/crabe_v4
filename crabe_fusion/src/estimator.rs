pub mod robot;
pub mod ball;

use std::time::Instant;
use crabe_framework::data::world::Robot;

pub trait Estimator<T, O> {
    fn update(&mut self, observation: O, timestamp: Instant);
    fn estimate(&self);
}