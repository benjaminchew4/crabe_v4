use nalgebra::{Point2, Vector2, Vector3};
use crabe_framework::data::output::CommandPatch;
use crabe_framework::data::world::RobotVelocity;
use crabe_math::angles::angle_difference;
use crabe_math::geometry::frame_inv;
use crate::behaviors::{cond, seq, Behavior, Context, Node, State};
use crate::behaviors::blackboard::{InputPort, IntentWriter, OutputPort, Target};
use crate::utils::pose_to_frame;

pub struct MoveTo {
    speed: MoveSpeed,
    error_tolerance: f64,
    target: InputPort<Target>,
    movement: IntentWriter<RobotVelocity>
}

#[derive(Clone, Copy, Debug)]
pub enum MoveSpeed {
    Fast,
    Normal
}

impl MoveSpeed {
    pub fn angular(self) -> f64 {
        match self {
            MoveSpeed::Fast => 3.,
            MoveSpeed::Normal => 1.5
        }
    }

    pub fn linear(self) -> f64 {
        match self {
            MoveSpeed::Fast => 3.,
            MoveSpeed::Normal => 1.5
        }
    }
}

impl MoveTo {
    pub fn new(target: InputPort<Target>, movement: IntentWriter<RobotVelocity>) -> Self {
        Self {
            target,
            movement,
            speed: MoveSpeed::Normal,
            error_tolerance: 0.1
        }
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

impl MoveTo {

    fn compute(&mut self, ctx: &Context) -> (State, RobotVelocity) {
        let mut order = RobotVelocity::default();
        let robot = match ctx.robot() {
            Some(robot) => robot,
            None => return (State::Failure, order)
        };

        let ti = frame_inv(pose_to_frame(robot.pose()));

        // set the target position and orientation to the current position and orientation of the robot if they are not set

        // calculate position command
        let target = ctx.get(&self.target);
        //_tools.annotations.add_circle(vec!["target".to_string(), id.to_string()].join("-"),Circle::new(target, 0.1));
        let target_in_robot = ti * Point2::new(target.position.x, target.position.y);
        order.linear.x = target_in_robot[0];
        order.linear.y = target_in_robot[1];

        // if the robot is close to the target orientation, it will stop this moveto
        let arrived = order.linear.norm() < self.error_tolerance.into();
        if arrived {
            return (State::Success, order);
        }

        let orientation = target.orientation;
        order.angular = angle_difference(orientation, robot.orientation());


        // multiply by the speed factors
        let speed = self.speed.linear();
        order.linear.x = (speed * order.linear.x).into();
        order.linear.y = speed * order.linear.y;
        order.angular = self.speed.angular();


        (State::Running, order)
    }
}

impl Behavior for MoveTo {
    fn tick(&mut self, ctx: &mut Context) -> State {
        let (state, order) = self.compute(ctx);

        ctx.commit(&self.movement, order);
        state
    }
}