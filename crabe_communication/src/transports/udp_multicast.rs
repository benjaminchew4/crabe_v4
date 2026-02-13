use crate::transports::Transport;
use socket2::{Domain, Protocol, Socket, Type};
use std::io::Error;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;
use tokio::net::UdpSocket;

#[derive(Debug)]
pub struct UdpMulticastTransport {
    socket: UdpSocket,
}

impl UdpMulticastTransport {
    pub fn connect(ip: Ipv4Addr, port: u16) -> Result<Self, Error> {
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        socket.set_reuse_address(true)?;
        socket.set_nonblocking(true)?;
        socket.set_read_timeout(Some(Duration::from_millis(200)))?;
        socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port).into())?;
        socket.join_multicast_v4(&ip, &Ipv4Addr::UNSPECIFIED)?;

        Ok(UdpMulticastTransport {
            socket: UdpSocket::from_std(socket.into())?,
        })
    }
}

impl Transport for UdpMulticastTransport {
    async fn send(&mut self, buf: &[u8]) -> Result<usize, Error> {
        self.socket.send(buf).await
    }

    async fn recv(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        self.socket.recv_from(buf).await.map(|(len, _)| len)
    }
}
