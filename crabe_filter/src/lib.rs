pub mod filters;

use crabe_framework::data::fusion::FusionSnapshot;
use crabe_framework::data::geometry::Geometry;
use crabe_framework::data::input::InputSnapshot;
use crabe_framework::data::world::{AllyInfo, EnemyInfo, RobotMap, World};

trait Filter {
    fn apply(&self, world: &mut World, fusion: &FusionSnapshot);
}