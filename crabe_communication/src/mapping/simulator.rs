use crabe_framework::data::output::{Command, Kick};
use crabe_protocol::protobuf::simulation_packet::{
    MoveLocalVelocity, RobotCommand, RobotControl, RobotMoveCommand, robot_move_command,
};

pub fn map_command(id: u8, command: Command) -> RobotCommand {
    let (kick_speed, kick_angle) = match &command.kick {
        None => (0.0, 0.0),
        Some(Kick::StraightKick { power }) => (*power, 0.0),
        Some(Kick::ChipKick { power }) => (*power, 45.0),
    };

    RobotCommand {
        id: id as u32,
        move_command: Some(RobotMoveCommand {
            command: Some(robot_move_command::Command::LocalVelocity(
                MoveLocalVelocity {
                    forward: command.forward_velocity,
                    left: command.left_velocity,
                    angular: command.angular_velocity,
                },
            )),
        }),
        kick_speed: Some(kick_speed),
        kick_angle: Some(kick_angle),
        dribbler_speed: Some(command.dribbler),
    }
}

pub fn map_commands(commands: impl Iterator<Item = (u8, Command)>) -> RobotControl {
    RobotControl {
        robot_commands: commands
            .map(|(id, command)| map_command(id, command))
            .collect(),
    }
}
