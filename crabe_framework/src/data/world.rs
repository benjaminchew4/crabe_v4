mod robot;

pub use self::robot::{
    AllyInfo, EnemyInfo, Pose, Robot, RobotAcceleration, RobotKinematics, RobotMap, RobotVelocity,
};
use std::collections::HashMap;
use std::time::{Duration, Instant};
pub use self::robot::{
    AllyInfo, EnemyInfo, Pose, Robot, RobotKinematics, RobotAcceleration, RobotMap, RobotVelocity,
};

use serde_with::serde_as;

mod ball;
pub use self::ball::{Ball, BallTouchInfo};

mod team;
pub use self::team::{Team, TeamColor, TeamRole};

pub mod game_data;
pub mod game_state;
pub mod stage_info;

pub use self::game_data::GameData;

use crate::data::geometry::Geometry;

use serde::Serialize;

/// The `World` struct represents the state of the world in the SSL game,
/// containing information about the game state, the field geometry, the robots and the ball.
#[serde_as]
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct World {
    /// The current state of the game.
    pub data: GameData,
    /// The geometry of the field, including its dimensions and the positions of goals and other areas.
    pub geometry: Geometry,
    /// A map of all the ally robots in the game, identified by their unique ID.
    #[serde_as(as = "Vec<(_, _)>")]
    pub allies_bot: RobotMap<AllyInfo>,
    /// A map of all the enemy robots in the game, identified by their unique ID.
    #[serde_as(as = "Vec<(_, _)>")]
    pub enemies_bot: RobotMap<EnemyInfo>,
    /// The current position and state of the ball, if it is visible.
    pub ball: Option<Ball>,
    /// The team color of our team.
    pub team_color: TeamColor,
    #[serde(skip)]
    pub timestamp: Instant,
    #[serde(skip)]
    pub created_at: Instant,
    pub keeper_id: u8,
}

#[serde_as]
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WorldSnapshot {
    /// The current state of the game.
    pub data: GameData,
    /// The geometry of the field, including its dimensions and the positions of goals and other areas.
    pub geometry: Geometry,
    /// A map of all the ally robots in the game, identified by their unique ID.
    #[serde_as(as = "Vec<(_, _)>")]
    pub allies_bot: RobotMap<AllyInfo>,
    /// A map of all the enemy robots in the game, identified by their unique ID.
    #[serde_as(as = "Vec<(_, _)>")]
    pub enemies_bot: RobotMap<EnemyInfo>,
    /// The current position and state of the ball, if it is visible.
    pub ball: Option<Ball>,
    /// The team color of our team.
    pub team_color: TeamColor,
    pub timestamp: Duration,
}

pub struct WorldConfig {
    pub team_color: TeamColor,
    pub change_side: bool,
    pub keeper_id: u8,
}

impl World {
    /// Creates a new `World` instance
    pub fn new(cfg: WorldConfig) -> Self {
        Self {
            data: GameData::new(cfg.team_color, cfg.change_side),
            geometry: Default::default(),
            allies_bot: Default::default(),
            enemies_bot: Default::default(),
            ball: None,
            keeper_id: cfg.keeper_id,
            team_color: cfg.team_color,
            timestamp: Instant::now(), // TODO: don't forget to update
            created_at: Instant::now(),
        }
    }

    pub fn restore(&mut self, snapshot: WorldSnapshot) {
        self.allies_bot = snapshot.allies_bot;
        self.enemies_bot = snapshot.enemies_bot;
        self.ball = snapshot.ball;
        // TODO
    }
    
    pub fn snapshot(&self) -> WorldSnapshot {
        WorldSnapshot {
            allies_bot: self.allies_bot.clone(),
            enemies_bot: self.enemies_bot.clone(),
            ball: self.ball.clone(),
            data: self.data.clone(),
            team_color: self.team_color,
            geometry: self.geometry.clone(),
            timestamp: self.timestamp.duration_since(self.created_at),
        }
    }
}