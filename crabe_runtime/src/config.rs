pub mod common;
pub mod endpoints;
pub mod filters;
pub mod fusion;
pub mod web;

use crate::config::common::CommonConfig;
use crate::config::endpoints::EndpointConfig;
use crate::config::filters::FilterConfig;
use crate::config::fusion::FusionConfig;
use crate::config::web::WebConfig;
use conf::{Conf, Serialize};
use serde::Deserialize;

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
    #[conf(flatten)]
    pub web: WebConfig,
    #[conf(long)]
    pub keeper: u8,
}
