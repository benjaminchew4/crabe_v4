use std::io::Error;
pub mod udp;

pub trait Transport {
    fn send(&mut self, buf: &[u8]) -> Result<usize, Error>;
    fn recv(&mut self, buf: &mut [u8]) -> Result<usize, Error>;
}