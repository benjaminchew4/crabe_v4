use nalgebra::Vector3;
use crabe_framework::data::output::{Command, CommandPatch, Kick};
use crate::behavior_tree::{Node, State};
use crate::behaviors::Context;
use crate::tree::State;

struct MoveTo {
    pub fast: bool,
}

impl MoveTo {
    fn compute(&mut self, ctx: &Context) -> Option<(State, Vector3<f32>)> {
        let robot = ctx.robot()?;
        let mut order = Vector3::new(0., 0., 0.);

        let ti = frame_inv(robot_frame(robot));

        // set the target position and orientation to the current position and orientation of the robot if they are not set

        // calculate position command
        let mut target = Point2::new(ctx.target.x, ctx.target.y);
        _tools.annotations.add_circle(vec!["target".to_string(), id.to_string()].join("-"),Circle::new(target, 0.1));
        let target_in_robot = ti * Point2::new(target.x, target.y);
        order.x = target_in_robot[0];
        order.y = target_in_robot[1];

        // calculate orientation command
        let orientation = self.orientation.unwrap();
        order.z = angle_difference(orientation, robot.pose.orientation);

        // if the robot is close to the target orientation, it will stop this moveto
        let arrived = order.norm() < ERR_TOLERANCE;
        if arrived {
            return (State::Success, order);
        }

        // mutliply by the speed factors
        let speed = if self.fast { GOTO_SPEED_FAST } else { GOTO_SPEED };
        let rotation = if self.fast { GOTO_ROTATION_FAST } else { GOTO_ROTATION };
        order.x = speed * order.x;
        order.y = speed * order.y;
        order.z = rotation * order.z;

        ()
    }
}

impl Node<Context<'_>> for MoveTo {
    fn tick(&mut self, ctx: &Context) -> State {
        if let Some(cmd) = self.compute(ctx) {
            ctx.command = cmd;
        }

        S
    }
}