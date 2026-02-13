use conf::{Conf, Deserialize, Serialize};
use crabe_framework::data::world::TeamColor;

#[derive(Conf, Serialize, Deserialize)]
#[conf(serde)]
pub struct CommonConfig {
    #[conf(long, short)]
    pub team_color: TeamColor,
}
