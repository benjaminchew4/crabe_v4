use crate::mapping::common::create_date_time;
use crabe_framework::constant::MAX_ID_ROBOTS;
use crabe_framework::data::input::vision::{
    VisionBall, VisionFrame, VisionFrameInfo, VisionGeometry, VisionRobot,
};
use crabe_protocol::protobuf::vision_packet::{
    SslDetectionBall, SslDetectionFrame, SslDetectionRobot, SslGeometryData,
};
use jiff::Timestamp;
use nalgebra::{Point2, Point3};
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
    VisionGeometry::default() // TODO
}
