use std::collections::HashMap;
use crate::data::geometry::Geometry;
use crate::data::input::vision::VisionGeometry;
use crate::data::world::{Ball, RobotKinematics};

pub struct KinematicsSnapshot {
    pub allies: HashMap<u8, RobotKinematics>,
    pub enemies: HashMap<u8, RobotKinematics>,
    pub ball: Option<Ball>
}

pub struct FusionSnapshot {
    pub kinematics: KinematicsSnapshot,
    pub geometry: Option<VisionGeometry>
}