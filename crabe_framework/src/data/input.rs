pub mod vision;

use crate::data::output::FeedbackMap;
use crabe_protocol::protobuf::game_controller_packet::Referee;
use crabe_protocol::protobuf::vision_packet::SslWrapperPacket;
use std::fmt::Debug;
use crate::data::geometry::Geometry;
use crate::data::input::vision::VisionFrame;

/// Represents the data received by the software from external sources and
/// passed through the filters.
#[derive(Debug, Default)]
pub struct InputSnapshot {
    /// Vision packet received by the software. This can come from a simulator
    /// or SSL-Vision.
    pub vision_frames: Vec<VisionFrame>,
    /// Game controller packet received by the software. This can come from
    /// SSL-Game-Controller.
    pub gc_packet: Vec<Referee>,
    /// Simulator or USB Packet that provides feedback from the robot,
    /// such as odometry or infrared data.
    pub feedback: FeedbackMap,
    pub geometry: Option<Geometry>
}

pub enum PacketSource {
    Vision,
    GameController
}

pub struct PacketEvent {
    
}