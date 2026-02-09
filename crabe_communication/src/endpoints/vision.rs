use crate::endpoints::{BUFFER_SIZE, EndpointError};
use crate::mapping::vision::{map_frame, map_geometry};
use crate::transports::Transport;
use crabe_framework::data::input::vision::{VisionFrame, VisionGeometry};
use crabe_framework::runnable::{AsyncRunnable, CancellationToken, ThreadError};
use crabe_protocol::protobuf::vision_packet::SslWrapperPacket;
use flume::Sender;
use prost::Message;
use std::fmt::Debug;
use std::io::{Bytes, Cursor};
use tokio::select;
use tracing::{info, warn};

#[derive(Debug)]
pub struct VisionReceiver<T: Debug> {
    transport: T,
    frame_tx: Sender<VisionFrame>,
    geometry_tx: Sender<VisionGeometry>,
}

impl<T: Transport> VisionReceiver<T> {
    pub fn new(
        transport: T,
        frame_tx: Sender<VisionFrame>,
        geometry_tx: Sender<VisionGeometry>,
    ) -> Self {
        Self {
            transport,
            frame_tx,
            geometry_tx,
        }
    }

    async fn try_recv(&mut self, buf: &mut [u8; BUFFER_SIZE]) -> Result<(), EndpointError> {
        let mut buf: [u8; BUFFER_SIZE] = [0u8; BUFFER_SIZE];
        let len = self.transport.recv(&mut buf).await?;
        let packet =
            SslWrapperPacket::decode(Cursor::new(&buf[0..len])).map_err(EndpointError::Decode)?;
        //info!("Received vision packet");
        if let Some(raw_frame) = packet.detection {
            let frame = map_frame(raw_frame);
            self.frame_tx
                .send(frame)
                .map_err(|_| EndpointError::ChannelClosed)?;
        }

        if let Some(raw_geometry) = packet.geometry {
            let geometry = map_geometry(raw_geometry);
            self.geometry_tx
                .send(geometry)
                .map_err(|_| EndpointError::ChannelClosed)?;
        }

        Ok(())
    }
}

impl<T: Transport> AsyncRunnable for VisionReceiver<T> {
    fn run(&mut self, cancel: CancellationToken) -> impl Future<Output = Result<(), ThreadError>> {
        async move {
            let mut buf = [0u8; BUFFER_SIZE];
            loop {
                select! {
                    _ = cancel.cancelled() => break,
                    res = self.try_recv(&mut buf) => match res {
                        Ok(()) => {
                            //info!("Vision received: {:?}", buf);
                        },
                        Err(e) if e.is_fatal() => return Err(e.into()),
                        Err(e) => warn!("{:?}", e)
                    }
                }
            }

            Ok(())
        }
    }
}
