use std::io;
use std::io::Error;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use socket2::{Domain, Protocol, Socket, Type};
use crate::transport::Transport;

pub struct UdpTransport {
    socket: UdpSocket,
}

impl UdpTransport {
    pub fn connect_udp_multicast(ip: Ipv4Addr, port: u16) -> Result<Self, Error> {
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        socket.set_reuse_address(true)?;
        socket.set_nonblocking(true)?;
        socket.bind(&SocketAddrV4::new(ip, port).into())?;
        socket.join_multicast_v4(&ip, &Ipv4Addr::UNSPECIFIED)?;
        Ok(UdpTransport { socket: socket.into() })
    }

    pub fn connect_udp(ip: Ipv4Addr, port: u16) -> Result<Self, Error> {
        let socket = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0))?;
        socket.set_nonblocking(true)?;
        socket.connect(SocketAddrV4::new(ip, port))?;
        Ok(UdpTransport { socket })
    }
}

impl Transport for UdpTransport {
    fn send(&mut self, buf: &[u8]) -> Result<usize, Error> {
        self.socket.send(buf)
    }

    fn recv(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        self.socket.recv(buf)
    }
}
