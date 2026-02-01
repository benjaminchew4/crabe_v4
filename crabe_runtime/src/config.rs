pub mod endpoints;

use std::net::Ipv4Addr;
use conf::{Conf, Serialize};
use serde::Deserialize;
use crabe_framework::data::world::TeamColor;
use crate::config::endpoints::EndpointConfig;

#[derive(Conf, Serialize, Deserialize)]
#[conf(serde)]
pub struct Config {
    #[conf(flatten)]
    pub endpoints: EndpointConfig,
    #[conf(short, long)]
    pub team_color: TeamColor,
    #[conf(long)]
    pub change_side: bool,
}