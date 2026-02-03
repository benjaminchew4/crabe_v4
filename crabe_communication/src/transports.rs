use std::fmt::Debug;
use std::io::Error;
pub mod udp;
pub mod udp_multicast;

pub trait Transport: Debug + Send + 'static {
    fn send(&mut self, buf: &[u8]) -> Result<usize, Error>;
    fn recv(&mut self, buf: &mut [u8]) -> Result<usize, Error>;
}