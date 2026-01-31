use nalgebra::{Point2, Vector3};
use crabe_math::angles::angle_difference;
use crabe_math::geometry::frame_inv;
use crate::behaviors::{Behavior, Context, State};
use crate::utils::pose_to_frame;

pub struct MoveTo {
    speed: MoveSpeed,
    error_tolerance: f64
}

pub enum MoveSpeed {
    Fast,
    Normal
}

impl MoveTo {
    pub fn new() -> Self {
        unimplemented!();
    }

    pub fn with_speed(mut self, speed: MoveSpeed) -> Self {
        self.speed = speed;
        self
    }

    pub fn with_error_tolerance(mut self, error_tolerance: f64) -> Self {
        self.error_tolerance = error_tolerance;
        self
    }
}

const GOTO_SPEED: f64 = 1.5;
/// The overshooting factor to make the robot get faster to the real target.
const GOTO_SPEED_FAST: f64 = 3.;
/// The default factor speed for the robot to rotate towards the target orientation.
const GOTO_ROTATION: f64 = 1.5;
/// The overshooting factor to make the robot rotate faster to the real target.
const GOTO_ROTATION_FAST: f64 = 3.;

impl MoveTo {

    fn compute(&mut self, ctx: &Context) -> (State, Vector3<f64>) {
        let mut order = Vector3::new(0., 0., 0.);

        let robot = match ctx.robot() {
            Some(robot) => robot,
            None => return (State::Failure, order)
        };

        let ti = frame_inv(pose_to_frame(robot.pose()));

        // set the target position and orientation to the current position and orientation of the robot if they are not set

        // calculate position command
        let target = Point2::new(ctx.target.x, ctx.target.y);
        //_tools.annotations.add_circle(vec!["target".to_string(), id.to_string()].join("-"),Circle::new(target, 0.1));
        let target_in_robot = ti * Point2::new(target.x, target.y);
        order.x = target_in_robot[0];
        order.y = target_in_robot[1];

        // calculate orientation command
        let orientation = ctx.target.orientation;
        order.z = angle_difference(orientation.into(), robot.orientation()).into();

        // if the robot is close to the target orientation, it will stop this moveto
        let arrived = order.norm() < self.error_tolerance.into();
        if arrived {
            return (State::Success, order);
        }

        // mutliply by the speed factors
        let (speed, rotation) = match self.speed {
            MoveSpeed::Fast => (GOTO_SPEED_FAST, GOTO_ROTATION_FAST),
            MoveSpeed::Normal => (GOTO_SPEED, GOTO_ROTATION)
        };
        order.x = (speed * order.x).into();
        order.y = speed * order.y;
        order.z = rotation * order.z;

        (State::Running, order)
    }
}

impl Behavior for MoveTo {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let (state, order) = self.compute(ctx);
        ctx.command.left_velocity = Some(order.x as f32);
        ctx.command.forward_velocity = Some(order.y as f32);
        ctx.command.angular_velocity = Some(order.z as f32);
        state
    }
}