use nalgebra::Isometry2;
use crabe_framework::data::world::{Pose, Robot};
use crabe_math::geometry::frame;

pub fn pose_to_frame(pose: &Pose) -> Isometry2<f64> {
    frame(
        pose.position.x,
        pose.position.y,
        pose.orientation,
    )
}