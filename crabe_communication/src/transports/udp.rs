use std::io;
use std::io::Error;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;
use socket2::{Domain, Protocol, Socket, Type};
use tokio::net::UdpSocket;
use crate::transports::Transport;

#[derive(Debug)]
pub struct UdpTransport {
    socket: UdpSocket,
}

impl UdpTransport {
    pub fn connect(ip: Ipv4Addr, port: u16) -> Result<Self, Error> {
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        socket.set_reuse_address(true)?;
        socket.set_nonblocking(true)?;

        #[cfg(unix)]
        socket.set_reuse_port(true)?;

        socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port).into())?;
        socket.join_multicast_v4(&ip, &Ipv4Addr::UNSPECIFIED)?;

        socket.set_nonblocking(true)?;

        Ok(UdpTransport {
            socket: UdpSocket::from_std(socket.into())?
        })
    }
}

impl Transport for UdpTransport {
    fn send(&mut self, buf: &[u8]) -> impl Future<Output=Result<usize, Error>> {
        self.socket.send(buf)
    }

    fn recv(&mut self, buf: &mut [u8]) -> impl Future<Output=Result<usize, Error>> {
        self.socket.recv(buf)
    }
}
