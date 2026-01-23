pub trait Estimator<T, O> {
    fn update(&mut self, observation: O);
    fn estimate(&self);
}