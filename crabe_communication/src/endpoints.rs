pub mod simulator;
pub mod viewer;
pub mod vision;

pub const BUFFER_SIZE: usize = 4096;

use crabe_framework::runnable::ThreadError;
use socket2::{Domain, Protocol, Socket, Type};
use std::fmt::Display;
use std::io;
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};

#[derive(Debug)]
pub enum EndpointError {
    IO(io::Error),
    ChannelClosed,
    Timeout,
    Decode(prost::DecodeError),
    Encode(prost::EncodeError),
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
        match self {
            EndpointError::IO(e) => {
                match e.kind() {
                    ErrorKind::ConnectionRefused
                    | ErrorKind::WouldBlock
                    | ErrorKind::TimedOut
                    | ErrorKind::AddrNotAvailable => {
                        // recoverable
                        false
                    }
                    ErrorKind::PermissionDenied
                    | ErrorKind::AddrInUse
                    | ErrorKind::InvalidInput
                    | ErrorKind::NotConnected => {
                        // fatal
                        true
                    }
                    _ => {
                        // treat unknown errors as fatal by default
                        true
                    }
                }
            }
            _ => false,
        }
    }
}
