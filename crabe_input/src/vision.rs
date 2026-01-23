use std::collections::HashMap;

#[derive(Debug)]
pub struct VisionBall {
    pub position: Point3<f64>,
    pub frame_info: FrameInfo,
    pub confidence: f64,
}

#[derive(Debug)]
pub struct VisionRobot {
    pub id: u8,
    pub frame_info: FrameInfo,
    pub position: Point2<f64>,
    pub orientation: f64,
    pub confidence: f64,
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

pub struct VisionFrame {
    geometry: Option<VisionGeometry>,
    robots: HashMap<u8, VisionRobot>,
    ball: Option<VisionBall>,
}