use crate::data::geometry::Geometry;
use crate::data::input::vision::VisionGeometry;
use crate::data::world::{Ball, RobotKinematics};
use std::collections::HashMap;

#[derive(Debug)]
pub struct KinematicsSnapshot {
    pub allies: HashMap<u8, RobotKinematics>,
    pub enemies: HashMap<u8, RobotKinematics>,
    pub ball: Option<Ball>,
}

#[derive(Debug)]
pub struct FusionSnapshot {
    pub kinematics: KinematicsSnapshot,
    pub geometry: Option<VisionGeometry>,
}
