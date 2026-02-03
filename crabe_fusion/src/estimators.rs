pub mod robot;
pub mod ball;

use std::fmt::Debug;
use std::time::Instant;
use crabe_framework::data::world::Robot;

pub trait Estimator<T, O>: Send + Debug {
    fn update(&mut self, observation: O);
    fn estimate(&self) -> T;
}