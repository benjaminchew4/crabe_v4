pub trait Estimator<T, O> {
    fn update(&mut self, observation: O, timestamp: Instant);
    fn estimate(&self);
}