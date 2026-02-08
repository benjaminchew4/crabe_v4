pub mod managers;
pub mod plans;
pub mod engine;
pub mod behaviors;
pub mod strategies;
mod utils;
pub mod assignment;
mod plays;

pub enum Role {
    Attacker,
    Support,
    Defender,
    Keeper,
}

pub enum Goal {

}