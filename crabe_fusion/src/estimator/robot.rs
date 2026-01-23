use crabe_framework::data::output::CommandMap;
use crabe_framework::data::world::Robot;
use crabe_input::vision::RawRobot;
use crabe_io::raw::RawRobot;

struct Tracked {
    velocity: f32,
    pose: Pose,
}

struct RobotKinematics {
    velocity: f32,
    pose: Pose,
}


pub enum RobotObservation {
    Vision(VisionRobot),
    // Odometry,
    ExternalTracker(TrackedRobot)
}

struct ExternalRobotTrackerPassthrough {
    latest: TrackedRobot,
}

impl RobotEstimator for ExternalRobotTrackerPassthrough {
    fn update(&mut self, observation: RobotObservation, timestamp: Instant) {
        match observation {
            RobotObservation::ExternalTracker(tracked) => {

            }

            _ => {} // Ignore other observations
        }
    }

    fn estimate(&self) -> TrackedRobot {
        self.latest;
    }
}

struct SimpleRobotEstimator;

impl RobotEstimator for SimpleRobotEstimator {
    fn update(&mut self, observation: RobotObservation) {
        match observation {
        }
    }
}