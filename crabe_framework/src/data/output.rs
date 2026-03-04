use crate::data::world::WorldSnapshot;
use serde::Deserialize;
use std::collections::HashMap;

/// The FeedbackMap type is a hash map that stores feedback data for robots in the game.
/// Each robot is identified by its ID.
pub type FeedbackMap = HashMap<u32, Feedback>;

/// The Feedback struct contains information about the feedback data for a robot in the game.
#[derive(Debug)]
pub struct Feedback {
    /// A boolean value indicating whether the robot has possession of the ball.
    pub has_ball: bool,
    /// The current voltage level of the robot (only in real).
    pub voltage: f32,
}

/// The CommandMap type is a hash map that stores commands to be sent to the robots in the game.
/// Each robot is identified by its ID.

pub type CommandMap = HashMap<u8, Command>;

/// The Kick enum is used to specify the type of kick to be performed by a robot.
#[derive(Copy, Debug, Clone, Deserialize)]
pub enum Kick {
    /// A straight kick with the specified power.
    StraightKick { power: f32 },
    /// A chip kick (lob) with the specified power.
    ChipKick { power: f32 },
}

#[derive(Copy, Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Command {
    /// Velocity forward in m.s-1 (towards the dribbler)
    pub forward_velocity: f32,
    /// Velocity to the left in m.s-1
    pub left_velocity: f32,
    /// Angular velocity rad.s-1 in (counter-clockwise)
    pub angular_velocity: f32,
    /// Order to charge the capacitor of the robot
    pub charge: bool,
    /// Order to kick the ball, if None doesn't KICK
    pub kick: Option<Kick>,
    /// Dribbler speed in rounds per minute rpm
    pub dribbler: f32,
}

impl From<CommandPatch> for Command {
    fn from(patch: CommandPatch) -> Self {
        let mut cmd: Self = Default::default();
        cmd.apply(patch);
        cmd
    }
}

impl Command {
    pub fn apply(&mut self, patch: CommandPatch) {
        self.forward_velocity = patch.forward_velocity.unwrap_or(self.forward_velocity);
        self.left_velocity = patch.left_velocity.unwrap_or(self.left_velocity);
        self.angular_velocity = patch.angular_velocity.unwrap_or(self.angular_velocity);
        self.charge = patch.charge.unwrap_or(self.charge);
        self.kick = patch.kick.or(self.kick);
        self.dribbler = patch.dribbler.unwrap_or(self.dribbler);
    }
}

#[derive(Clone, Copy, Default)]
pub struct CommandPatch {
    /// Velocity forward in m.s-1 (towards the dribbler)
    pub forward_velocity: Option<f32>,
    /// Velocity to the left in m.s-1
    pub left_velocity: Option<f32>,
    /// Angular velocity rad.s-1 in (counter-clockwise)
    pub angular_velocity: Option<f32>,
    /// Order to charge the capacitor of the robot
    pub charge: Option<bool>,
    /// Order to kick the ball, if None doesn't KICK
    pub kick: Option<Kick>,
    /// Dribbler speed in rounds per minute rpm
    pub dribbler: Option<f32>,
}

impl CommandPatch {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn forward_velocity(mut self, forward_velocity: f32) -> CommandPatch {
        self.forward_velocity = Some(forward_velocity);
        self
    }

    pub fn left_velocity(mut self, left_velocity: f32) -> CommandPatch {
        self.left_velocity = Some(left_velocity);
        self
    }

    pub fn angular_velocity(mut self, angular_velocity: f32) -> CommandPatch {
        self.angular_velocity = Some(angular_velocity);
        self
    }

    pub fn charge(mut self, charge: bool) -> CommandPatch {
        self.charge = Some(charge);
        self
    }

    pub fn kick(mut self, kick: Kick) -> CommandPatch {
        self.kick = Some(kick);
        self
    }

    pub fn dribbler(mut self, dribbler: f32) -> CommandPatch {
        self.dribbler = Some(dribbler);
        self
    }
}

pub struct OutputBatch {
    pub commands: CommandMap,
    pub world_snapshot: WorldSnapshot,
}

pub struct ViewerOutput {}
