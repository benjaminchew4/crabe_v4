use crate::mapping::common::create_date_time;
use crabe_framework::constant::MAX_ID_ROBOTS;
use crabe_framework::data::input::vision::{
    FieldArc, FieldLine, VisionBall, VisionFrame, VisionFrameInfo, VisionGeometry, VisionRobot,
};
use crabe_math::shape::{Arc, Line};
use crabe_protocol::protobuf::vision_packet::{
    SslDetectionBall, SslDetectionFrame, SslDetectionRobot, SslGeometryData,
};
use jiff::Timestamp;
use nalgebra::{Point2, Point3};
use std::collections::HashMap;
use tracing::warn;

pub fn map_robot(raw: SslDetectionRobot) -> Option<VisionRobot> {
    raw.robot_id.and_then(|id| {
        if id > MAX_ID_ROBOTS as u32 {
            warn!("invalid id");
            None
        } else {
            Some(VisionRobot {
                id: id as u8,
                position: Point2::new(raw.x as f64 / 1000.0, raw.y as f64 / 1000.0),
                orientation: raw.orientation.unwrap_or(0.0) as f64,
                confidence: raw.confidence as f64,
            })
        }
    })
}

pub fn map_ball(raw: SslDetectionBall) -> VisionBall {
    VisionBall {
        position: Point3::new(
            raw.x as f64 / 1000.0,
            raw.y as f64 / 1000.0,
            raw.z.unwrap_or(0.0) as f64 / 1000.0,
        ),
        confidence: raw.confidence as f64,
    }
}

pub fn map_frame(mut raw: SslDetectionFrame) -> VisionFrame {
    let info = VisionFrameInfo {
        camera_id: raw.camera_id,
        frame_number: raw.frame_number,
        t_capture: create_date_time(raw.t_capture as i64),
    };

    VisionFrame {
        info,
        balls: raw.balls.drain(..).map(|b| map_ball(b)).collect(),
        blue_robots: raw
            .robots_blue
            .drain(..)
            .into_iter()
            .filter_map(|r| map_robot(r))
            .collect(),
        yellow_robots: raw
            .robots_yellow
            .into_iter()
            .filter_map(|r| map_robot(r))
            .collect(),
    }
}

pub fn map_geometry(raw: SslGeometryData) -> VisionGeometry {
    VisionGeometry {
        field_length: raw.field.field_length as f64 / 1000.0,
        field_width: raw.field.field_width as f64 / 1000.0,
        goal_width: raw.field.goal_width as f64 / 1000.0,
        goal_depth: raw.field.goal_depth as f64 / 1000.0,
        boundary_width: raw.field.boundary_width as f64 / 1000.0,
        field_lines: raw
            .field
            .field_lines
            .iter()
            .map(|line| {
                (
                    line.name.clone(),
                    FieldLine {
                        thickness: line.thickness as f64 / 1000.0,
                        line: Line {
                            start: Point2::new(
                                line.p1.x as f64 / 1000.0,
                                line.p1.y as f64 / 1000.0,
                            ),
                            end: Point2::new(line.p2.x as f64 / 1000.0, line.p2.y as f64 / 1000.0),
                        },
                    },
                )
            })
            .collect(),
        field_arcs: raw
            .field
            .field_arcs
            .iter()
            .map(|arc| {
                (
                    arc.name.clone(),
                    FieldArc {
                        thickness: arc.thickness as f64 / 1000.0,
                        arc: Arc {
                            center: Point2::new(
                                arc.center.x as f64 / 1000.0,
                                arc.center.y as f64 / 1000.0,
                            ),
                            radius: arc.radius as f64 / 1000.0,
                            start: arc.a1 as f64,
                            end: arc.a2 as f64,
                        },
                    },
                )
            })
            .collect(),
        penalty_area_depth: raw.field.penalty_area_depth.map(|v| v as f64 / 1000.0),
        penalty_area_width: raw.field.penalty_area_width.map(|v| v as f64 / 1000.0),
        center_circle_radius: raw.field.center_circle_radius.map(|v| v as f64 / 1000.0),
        line_thickness: raw.field.line_thickness.map(|v| v as f64 / 1000.0),
        goal_center_to_penalty_mark: raw
            .field
            .goal_center_to_penalty_mark
            .map(|v| v as f64 / 1000.0),
        goal_height: raw.field.goal_height.map(|v| v as f64 / 1000.0),
        ball_radius: raw.field.ball_radius.map(|v| v as f64 / 1000.0),
        max_robot_radius: raw.field.max_robot_radius.map(|v| v as f64 / 1000.0),
    }
}
