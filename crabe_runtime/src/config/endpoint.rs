use std::net::Ipv4Addr;
use std::str::FromStr;
use clap::ValueEnum;
use conf::{Conf, Deserialize, Serialize};
#[derive(Conf)]
pub struct EndpointConfig {
    #[conf(long)]
    pub enable_gc: bool,
    #[conf(long)]
    pub mode: RuntimeMode,
    #[conf(flatten)]
    pub sim_vision: UdpConfig,
    #[conf(flatten)]
    pub real_vision: UdpConfig,
    #[conf(flatten)]
    pub gc: UdpConfig,
    #[conf(flatten)]
    pub real: UdpConfig,
    #[conf(flatten)]
    pub simulator: UdpConfig,
}

impl EndpointConfig {
    pub fn active_vision(&self) -> &UdpConfig {
        match self.mode {
            RuntimeMode::Real => &self.real_vision,
            RuntimeMode::Simulator => &self.sim_vision,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub enum RuntimeMode {
    Real,
    Simulator,
}

impl FromStr for RuntimeMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "real" => Ok(Self::Real),
            "simulator" | "sim" => Ok(Self::Simulator),
            other => Err(format!("invalid runtime mode: {}", other)),
        }
    }
}

#[derive(Conf)]
pub struct UdpConfig {
    #[conf(long)]
    pub ip: Ipv4Addr,
    #[conf(long)]
    pub port: u16,
}

#[derive(Conf)]
pub struct UsbConfig {
    #[conf(long)]
    pub port: String,
    #[conf(long)]
    pub baud: u32,
}