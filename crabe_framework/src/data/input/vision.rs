use std::collections::HashMap;
use chrono::{DateTime, Utc};
use nalgebra::{Point2, Point3};
use crabe_math::shape::{Arc, Line};

#[derive(Clone, Debug)]
pub struct VisionFrameInfo {
    pub camera_id: u32,
    pub frame_number: u32,
    pub t_capture: DateTime<Utc>,
}

#[derive(Debug)]
pub struct VisionBall {
    pub position: Point3<f64>,
    pub frame_info: VisionFrameInfo,
    pub confidence: f64,
}

#[derive(Debug)]
pub struct VisionRobot {
    pub id: u8,
    pub frame_info: VisionFrameInfo,
    pub position: Point2<f64>,
    pub orientation: f64,
    pub confidence: f64,
}

#[derive(Debug)]
pub struct FieldLine {
    pub thickness: f64,
    pub line: Line,
}

#[derive(Debug)]
pub struct FieldArc {
    pub thickness: f64,
    pub arc: Arc,
}

#[derive(Debug, Default)]
pub struct VisionGeometry {
    pub field_length: f64,
    pub field_width: f64,
    pub goal_width: f64,
    pub goal_depth: f64,
    pub boundary_width: f64,
    pub field_lines: HashMap<String, FieldLine>,
    pub field_arcs: HashMap<String, FieldArc>, // pub last_update: Instant,
    pub penalty_area_depth: Option<f64>,
    pub penalty_area_width: Option<f64>,
    pub center_circle_radius: Option<f64>,
    pub line_thickness: Option<f64>,
    pub goal_center_to_penalty_mark: Option<f64>,
    pub goal_height: Option<f64>,
    pub ball_radius: Option<f64>,
    pub max_robot_radius: Option<f64>,
}

#[derive(Debug, Default)]
pub struct VisionFrame {
    pub blue_robots: HashMap<u8, VisionRobot>,
    pub yellow_robots: HashMap<u8, VisionRobot>,
    pub balls: Vec<VisionBall>,
}