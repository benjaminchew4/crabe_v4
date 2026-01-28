use crabe_framework::data::input::vision::{VisionBall, VisionFrame, VisionFrameInfo, VisionGeometry, VisionRobot};
use crabe_protocol::protobuf::vision_packet::{SslDetectionBall, SslDetectionFrame, SslDetectionRobot, SslGeometryData};

pub fn map_robot(frame_info: &VisionFrameInfo, raw: SslDetectionRobot) -> Option<VisionRobot> {
    raw.robot_id.and_then(|id| {
        if id > MAX_ID_ROBOTS as u32 {
            warn!("invalid id");
            None
        } else {
            Some(VisionRobot {
                id: id as u8,
                frame_info: frame_info.clone(),
                position: Point2::new(r.x as f64 / 1000.0, r.y as f64 / 1000.0),
                orientation: r.orientation.unwrap_or(0.0) as f64,
                confidence: r.confidence as f64,
            })
        }
    })
}

pub fn map_ball(frame_info: &VisionFrameInfo, raw: SslDetectionBall) -> VisionBall {
    VisionBall {
        frame_info: frame_info.clone(),
        position: Point3::new(
            raw.x as f64 / 1000.0,
            raw.y as f64 / 1000.0,
            raw.z.unwrap_or(0.0) as f64 / 1000.0,
        ),
        confidence: raw.confidence as f64,
    }
}


pub fn map_frame(raw: SslDetectionFrame) -> VisionFrame {
    let frame_info = VisionFrameInfo {
        camera_id: raw.camera_id,
        frame_number: raw.frame_number,
        t_capture: create_date_time(Utc::now().timestamp_millis()),
    };

    VisionFrame {
        balls: raw.balls.into_iter().map(
            |b| map_ball(&frame_info, b)
        ),
        blue_robots: raw.robots_yellow.into_iter().filter_map(
            |r| map_robot(&frame_info, r)
        ),
        yellow_robots: raw.robots_blue.into_iter().filter_map(
            |r| map_robot(&frame_info, r)
        )
    }
}

pub fn map_geometry(raw: SslGeometryData) -> VisionGeometry {
    unimplemented!();
}