mod vision;
pub const BUFFER_SIZE: usize = 4096;

use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use socket2::{Domain, Protocol, Socket, Type};
use crabe_framework::runnable::ThreadError;

enum EndpointError {
    IO(io::Error),
    ChannelClosed,
    Timeout,
    Decode(prost::DecodeError),
}

impl From<EndpointError> for ThreadError {
    fn from(err: EndpointError) -> ThreadError {
        match err {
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

pub fn connect_udp_multicast(ip: Ipv4Addr, port: u16) -> Result<UdpSocket, io::Error> {
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    socket.set_reuse_address(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&SocketAddrV4::new(ip, port).into())?;
    socket.join_multicast_v4(&ip, &Ipv4Addr::UNSPECIFIED)?;
    socket.into()
}

pub fn connect_udp(ip: Ipv4Addr, port: u16) -> Result<UdpSocket, io::Error> {
    let socket = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0))?;
    socket.set_nonblocking(true)?;
    socket.connect(SocketAddrV4::new(ip, port))?;
    Ok(socket)
}

pub fn recv_udp(socket: &UdpSocket, buf: &mut [u8]) -> Result<(usize, SocketAddr), EndpointError> {
    socket.recv_from(buf).map_err(|e| {
        let kind = e.kind();
        if kind == io::ErrorKind::TimedOut || kind == io::ErrorKind::WouldBlock {
            EndpointError::Timeout
        } else {
            EndpointError::IO(e)
        }
    })
}