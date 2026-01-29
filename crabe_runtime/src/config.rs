pub mod endpoint;

use std::net::Ipv4Addr;
use conf::Conf;
use crabe_framework::data::world::TeamColor;
use crate::config::endpoint::EndpointConfig;

//#[derive(Conf)]
pub struct Config {
    //#[conf(flatten)]
    pub endpoints: EndpointConfig,
    //#[conf(short)]
    pub team_color: TeamColor,
    //#[conf(short)]
    pub change_side: bool,
}