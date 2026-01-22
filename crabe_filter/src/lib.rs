use crabe_framework::data::geometry::Geometry;
use crabe_framework::data::input::InboundData;
use crabe_framework::data::world::{AllyInfo, EnemyInfo, RobotMap};


trait Filter {
    fn filter(&self, world: &mut World) -> FilterData;
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
