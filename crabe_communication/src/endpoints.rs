pub mod vision;
pub const BUFFER_SIZE: usize = 4096;

use std::fmt::Display;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use socket2::{Domain, Protocol, Socket, Type};
use crabe_framework::runnable::ThreadError;

pub enum EndpointError {
    IO(io::Error),
    ChannelClosed,
    Timeout,
    Decode(prost::DecodeError),
}

impl Display for EndpointError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        unimplemented!();
    }
}

impl From<io::Error> for EndpointError {
    fn from(err: io::Error) -> EndpointError {
        let kind = err.kind();
        if kind == io::ErrorKind::TimedOut || kind == io::ErrorKind::WouldBlock {
            EndpointError::Timeout
        } else {
            EndpointError::IO(err)
        }
    }
}

impl Into<ThreadError> for EndpointError {
    fn into(self) -> ThreadError {
        match self {
            EndpointError::IO(e) => ThreadError::IO(e),
            EndpointError::ChannelClosed => ThreadError::ChannelClosed,
            _ => unreachable!("Non-fatal errors should not be converted"),
        }
    }
}

impl EndpointError {
    fn is_fatal(&self) -> bool {
        matches!(self, EndpointError::IO(_)) || matches!(self, EndpointError::ChannelClosed)
    }
}