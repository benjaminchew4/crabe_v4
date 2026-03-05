use crate::config::endpoints::SocketConfig;
use conf::{Conf, Deserialize, Serialize};

#[derive(Conf, Serialize, Deserialize)]
#[conf(serde)]
pub struct WebConfig {
    #[conf(flatten, prefix)]
    pub server: SocketConfig,
}
