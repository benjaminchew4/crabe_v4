pub mod filters;

use std::fmt::Debug;
use crabe_framework::data::fusion::FusionSnapshot;
use crabe_framework::data::geometry::Geometry;
use crabe_framework::data::input::InputSnapshot;
use crabe_framework::data::world::{AllyInfo, EnemyInfo, RobotMap, World};

pub trait Filter: Send + Debug {
    fn apply(&self, world: &mut World, fusion: &FusionSnapshot);
}

impl Filter for FilterChain {
    fn apply(&self, world: &mut World, fusion: &FusionSnapshot) {
        for filters in &self.filters {
            filters.apply(world, fusion);
        }
    }
}

#[derive(Debug)]
pub struct FilterChain {
    filters: Vec<Box<dyn Filter>>,
}

impl FilterChain {
    pub fn new() -> Self {
        FilterChain { filters: vec![] }
    }

    pub fn add_filter(&mut self, filter: impl Filter + 'static) {
        self.filters.push(Box::new(filter));
        
    }
}