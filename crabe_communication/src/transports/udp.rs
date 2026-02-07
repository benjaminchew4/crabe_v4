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
    pub async fn connect(ip: Ipv4Addr, port: u16) -> Result<Self, Error> {
        let socket = UdpSocket::bind(SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0)).await?;
        socket.connect(SocketAddrV4::new(ip, port)).await?;

        Ok(UdpTransport {
            socket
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
