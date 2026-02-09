pub mod common;
pub mod endpoints;
pub mod filters;
pub mod fusion;

use crate::config::common::CommonConfig;
use crate::config::endpoints::EndpointConfig;
use crate::config::filters::FilterConfig;
use crate::config::fusion::FusionConfig;
use conf::{Conf, Serialize};
use crabe_framework::data::world::TeamColor;
use serde::Deserialize;
use std::net::Ipv4Addr;

#[derive(Conf, Serialize, Deserialize)]
#[conf(serde)]
pub struct Config {
    #[conf(long)]
    pub change_side: bool,
    #[conf(flatten)]
    pub endpoints: EndpointConfig,
    #[conf(flatten)]
    pub fusion: FusionConfig,
    #[conf(flatten)]
    pub filters: FilterConfig,
    #[conf(flatten)]
    pub common: CommonConfig,
    #[conf(long)]
    pub keeper: u8,
}
