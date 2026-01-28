use std::io;
use std::net::UdpSocket;
use std::sync::mpsc::Sender;
use crabe_framework::runnable::{CancelToken, Runnable, ThreadError};
use crabe_protocol::protobuf::vision_packet::SslWrapperPacket;
use crate::endpoint::{recv_udp, EndpointError, BUFFER_SIZE};
use prost::Message;
use crabe_framework::data::input::vision::VisionFrame;
use log::warn;

struct VisionReceiver {
    socket: UdpSocket,
    tx: Sender<VisionFrame>
}

fn map_vision(raw: SslWrapperPacket) -> VisionFrame {
    unimplemented!();
}

impl VisionReceiver {
    fn try_recv(&mut self, buf: &mut [u8; BUFFER_SIZE]) -> Result<(), EndpointError> {
        let (len, _addr) = recv_udp(&self.socket, buf)?;
        let raw = SslWrapperPacket::decode(&buf[..len]).map_err(EndpointError::Decode)?;
        let frame = map_vision(raw);
        self.tx.send(frame).map_err(|_| EndpointError::ChannelClosed)
    }
}

impl Runnable for VisionReceiver {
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