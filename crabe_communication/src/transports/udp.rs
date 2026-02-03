use std::io;
use std::io::Error;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::time::Duration;
use socket2::{Domain, Protocol, Socket, Type};
use crate::transports::Transport;

#[derive(Debug)]
pub struct UdpTransport {
    socket: UdpSocket,
}

impl UdpTransport {
    pub fn connect(ip: Ipv4Addr, port: u16) -> Result<Self, Error> {
        let socket = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0))?;
        //socket.set_nonblocking(true)?;
        socket.set_read_timeout(Some(Duration::from_millis(200)))?;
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
