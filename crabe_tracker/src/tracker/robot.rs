use crabe_framework::data::world::Robot;
use crabe_input::vision::RawRobot;
use crabe_io::raw::RawRobot;

pub struct RobotTracker<T> {
    packets: ConstGenericRingBuffer<RawRobot, PACKET_BUFFER_SIZE>,
    estimate: Robot<T>,
    last_seen: Instant,
}

struct Tracker<R, T> {
    packets: ConstGenericRingBuffer<R, PACKET_BUFFER_SIZE>,
    estimate: T,
    last_seen: Instant,
}

struct RobotData {
    
}

pub type RobotTracker<T> = Tracker<RawRobot, Robot<T>>;

impl<R, T> Tracker<R, RobotTracker<T>> {
    pub fn estimate(&self) -> &Robot<T> {
        &self.estimate
    }
}

impl<T> Tracker<RawRobot, RobotTracker<T>> {
    pub fn update(&mut self, packet: RawRobot) {
        self.last_seen =
            self.estimate.pose.position = packet.position;
        self.packets.push(packet);
        if (packet.frame_info.t_capture >= self.last_seen) {
            self.last_seen = packet.t_capture;
        }


        self.estimate.velocity.linear = estimate_velocity(&self.packets);
    }
}

impl<T> RobotTracker<T> {

}

fn estimate_velocity(packets: &Vec<RawRobot>) {

}
