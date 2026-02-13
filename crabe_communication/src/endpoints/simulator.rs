use crate::endpoints::{BUFFER_SIZE, EndpointError};
use crate::mapping::simulator::map_commands;
use crate::mapping::vision::{map_frame, map_geometry};
use crate::transports::Transport;
use crabe_framework::data::output::{Command, CommandMap, Feedback, FeedbackMap};
use crabe_framework::runnable::{AsyncRunnable, CancellationToken, Runnable, ThreadError};
use crabe_protocol::protobuf::simulation_packet::{RobotControl, RobotFeedback};
use crabe_protocol::protobuf::vision_packet::SslWrapperPacket;
use flume::{Receiver, RecvError, Sender};
use prost::Message;
use prost::bytes::BytesMut;
use std::io::Bytes;
use std::pin::Pin;
use tokio::select;
use tracing::{info, warn};

#[derive(Debug)]
pub struct Simulator<T> {
    transport: T,
    command_rx: Receiver<CommandMap>,
    feedback_tx: Sender<FeedbackMap>,
}

impl<T: Transport> Simulator<T> {
    pub fn new(
        transport: T,
        command_rx: Receiver<CommandMap>,
        feedback_tx: Sender<FeedbackMap>,
    ) -> Self {
        Self {
            transport,
            command_rx,
            feedback_tx,
        }
    }

    async fn step(&mut self, buf: &mut BytesMut) -> Result<(), EndpointError> {
        buf.clear(); // TODO?
        let commands = self
            .command_rx
            .recv_async()
            .await
            .map_err(|_| EndpointError::ChannelClosed)?;
        let request = map_commands(commands.into_iter());
        request.encode(buf).map_err(EndpointError::Encode)?;
        self.transport
            .send(&buf[..])
            .await
            .map_err(EndpointError::IO)?;
        Ok(())
    }
}

impl<T: Transport> AsyncRunnable for Simulator<T> {
    fn run(&mut self, cancel: CancellationToken) -> impl Future<Output = Result<(), ThreadError>> {
        async move {
            let mut buf = BytesMut::new();
            println!("Running");
            loop {
                select! {
                    _ = cancel.cancelled() => break,
                    res = self.step(&mut buf) => match res {
                        Ok(()) => {
                            //println!("Command sent: {:?}", buf);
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
