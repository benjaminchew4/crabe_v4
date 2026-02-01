use nalgebra::{Point2, Vector2, Vector3};
use crabe_framework::data::output::CommandPatch;
use crabe_math::angles::angle_difference;
use crabe_math::geometry::frame_inv;
use crate::behaviors::{cond, seq, Behavior, Context, Node, State};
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

impl MoveTo {

    fn compute(&mut self, ctx: &Context) -> (State, Vector2<f64>) {
        let mut order = Vector2::new(0., 0.);

        let robot = match ctx.robot() {
            Some(robot) => robot,
            None => return (State::Failure, order)
        };

        let ti = frame_inv(pose_to_frame(robot.pose()));

        // set the target position and orientation to the current position and orientation of the robot if they are not set

        // calculate position command
        let target = ctx.target().position;
        //_tools.annotations.add_circle(vec!["target".to_string(), id.to_string()].join("-"),Circle::new(target, 0.1));
        let target_in_robot = ti * Point2::new(target.x, target.y);
        order.x = target_in_robot[0];
        order.y = target_in_robot[1];

        // if the robot is close to the target orientation, it will stop this moveto
        let arrived = order.norm() < self.error_tolerance.into();
        if arrived {
            return (State::Success, order);
        }

        // mutliply by the speed factors
        let speed = match self.speed {
            MoveSpeed::Fast => GOTO_SPEED_FAST,
            MoveSpeed::Normal => GOTO_SPEED
        };
        order.x = (speed * order.x).into();
        order.y = speed * order.y;

        (State::Running, order)
    }
}

impl Behavior for MoveTo {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let (state, order) = self.compute(ctx);
        ctx.commit(
            CommandPatch::new()
                .left_velocity(order.x as f32)
                .forward_velocity(order.y as f32)
        );
        state
    }
}