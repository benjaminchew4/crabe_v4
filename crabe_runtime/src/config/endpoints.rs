use conf::{Conf, Deserialize, Serialize};
use figment::Profile;
use std::net::Ipv4Addr;
use std::str::FromStr;

#[derive(Conf, Serialize, Deserialize)]
#[conf(serde)]
pub struct EndpointConfig {
    #[conf(long)]
    pub enable_gc: bool,
    #[conf(flatten, prefix)]
    pub vision: SocketConfig,
    #[conf(flatten, prefix)]
    pub gc: SocketConfig,
    #[conf(flatten, prefix)]
    pub base_station: Option<UsbConfig>,
    #[conf(flatten, prefix = "sim_blue")]
    pub simulator_blue: Option<SocketConfig>,
    #[conf(flatten, prefix = "sim_yellow")]
    pub simulator_yellow: Option<SocketConfig>,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub enum RuntimeMode {
    #[serde(alias = "real")]
    Real,
    #[serde(alias = "sim")]
    Simulator,
}

impl Into<Profile> for RuntimeMode {
    fn into(self) -> Profile {
        match self {
            RuntimeMode::Real => Profile::new("real"),
            RuntimeMode::Simulator => Profile::new("sim"),
        }
    }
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

#[derive(Conf, Serialize, Deserialize)]
#[conf(serde)]
pub struct SocketConfig {
    #[conf(long)]
    pub ip: Ipv4Addr,
    #[conf(long)]
    pub port: u16,
}

#[derive(Conf, Serialize, Deserialize)]
#[conf(serde)]
pub struct UsbConfig {
    #[conf(long)]
    pub port: String,
    #[conf(long)]
    pub baud: u32,
}
