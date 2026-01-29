
use std::sync::mpsc::Sender;
use crabe_framework::runnable::{CancelToken, Runnable, ThreadError};
use crabe_protocol::protobuf::vision_packet::{SslDetectionFrame, SslDetectionRobot, SslGeometryData, SslWrapperPacket};
use crate::endpoints::{EndpointError, BUFFER_SIZE};
use prost::Message;
use crabe_framework::data::input::vision::{VisionFrame, VisionFrameInfo, VisionGeometry, VisionRobot};
use log::warn;
use crate::mapping::vision::{map_frame, map_geometry};
use crate::transports::Transport;

pub struct VisionReceiver<T> {
    transport: T,
    frame_tx: Sender<VisionFrame>,
    geometry_tx: Sender<VisionGeometry>,
}

impl<T: Transport + Send + 'static> VisionReceiver<T> {
    pub fn new(transport: T, frame_tx: Sender<VisionFrame>, geometry_tx: Sender<VisionGeometry>) -> Self {
        Self {
            transport,
            frame_tx,
            geometry_tx
        }
    }

    fn try_recv(&mut self, buf: &mut [u8; BUFFER_SIZE]) -> Result<(), EndpointError> {
        let len = self.transport.recv(buf)?;
        let packet = SslWrapperPacket::decode(&buf[..len])
            .map_err(EndpointError::Decode)?;
        if let Some(raw_frame) = packet.detection {
            let frame = map_frame(raw_frame);
            self.frame_tx.send(frame).map_err(|_| EndpointError::ChannelClosed)?;
        }

        if let Some(raw_geometry) = packet.geometry {
            let geometry = map_geometry(raw_geometry);
            self.geometry_tx.send(geometry).map_err(|_| EndpointError::ChannelClosed)?;
        }

        Ok(())
    }
}

impl<T: Transport + Send + 'static> Runnable for VisionReceiver<T> {
    fn run(&mut self, cancel: CancelToken) -> Result<(), ThreadError> {
        let mut buf = [0u8; BUFFER_SIZE];
        while !cancel.is_cancelled() {
            match self.try_recv(&mut buf) {
                Ok(()) => continue,
                Err(e) if e.is_fatal() => return Err(e.into()),
                Err(e) => warn!("Vision: {e}")
            }
        }

        Ok(())
    }
}