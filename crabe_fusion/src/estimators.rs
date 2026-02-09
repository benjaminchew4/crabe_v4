pub mod ball;
pub mod robot;

use crabe_framework::data::world::Robot;
use std::fmt::Debug;
use std::time::Instant;

pub trait Estimator<T, O>: Send + Debug {
    fn update(&mut self, observation: O);
    fn estimate(&self) -> T;
}
