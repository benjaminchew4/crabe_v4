use crabe_framework::data::output::CommandMap;
use crabe_framework::data::world::Robot;
use crabe_input::vision::RawRobot;
use crabe_io::raw::RawRobot;

pub enum RobotObservation {
    Vision(VisionRobot),
    // Odometry
}

struct SimpleRobotEstimator;