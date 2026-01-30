pub mod robot;
pub mod ball;

use std::time::Instant;
use crabe_framework::data::world::Robot;

pub trait Estimator<T, O>: Send {
    fn update(&mut self, observation: O);
    fn estimate(&self) -> T;
}