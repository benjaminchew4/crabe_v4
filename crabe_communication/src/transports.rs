use std::fmt::Debug;
use std::io::Error;
pub mod udp;
pub mod udp_multicast;

pub trait Transport: Debug + Send + 'static {
    fn send(&mut self, buf: &[u8]) -> impl Future<Output = Result<usize, Error>> + Send;
    fn recv(&mut self, buf: &mut [u8]) -> impl Future<Output = Result<usize, Error>> + Send;
}
