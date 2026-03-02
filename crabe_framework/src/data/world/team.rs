use crate::data::referee::TeamInfo;
use serde::{Deserialize, Serialize};
use strum::EnumString;

/// The `TeamColor` enum represents the color of a team in the SSL game, either blue or yellow.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, Eq, PartialEq, Hash, EnumString, Default)]
#[serde(rename_all = "camelCase")]
pub enum TeamColor {
    #[strum(serialize = "blue", serialize = "b")]
    #[default]
    Blue,
    #[strum(serialize = "yellow", serialize = "y")]
    Yellow,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, Eq, PartialEq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum TeamRole {
    Allies,
    Enemies,
}

impl TeamRole {
    /// Returns the associated color for the role
    pub fn get_color(&self, current_color: TeamColor) -> TeamColor {
        match self {
            TeamRole::Allies => current_color,
            TeamRole::Enemies => current_color.opposite(),
        }
    }

    pub fn all() -> [TeamRole; 2] {
        [TeamRole::Allies, TeamRole::Enemies]
    }
}

impl TeamColor {
    /// Returns the opposite color of the current color.
    pub fn opposite(&self) -> Self {
        match self {
            TeamColor::Blue => TeamColor::Yellow,
            TeamColor::Yellow => TeamColor::Blue,
        }
    }
}

/// The `Team` struct represents a team in the SSL game, including its color and optional name.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    /// The color of the team.
    pub color: TeamColor,
    /// Information about the team, provided by the game controller
    pub info: Option<TeamInfo>,
}

impl Team {
    /// Creates a new team with the given color.
    pub fn with_color(color: TeamColor) -> Self {
        Self { color, info: None }
    }

    /// Updates the stored info about the
    pub fn update_info(&mut self, infos: &TeamInfo) {
        self.info = Some(infos.clone());
    }
}
