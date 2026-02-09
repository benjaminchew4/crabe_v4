use conf::{Conf, Deserialize, Serialize};

#[derive(Conf, Serialize, Deserialize)]
#[conf(serde)]
pub struct FilterConfig {
    // TODO
}
