use jiff::{Error, Timestamp};
use tracing::error;

pub fn create_date_time(t_capture: i64) -> Timestamp {
    Timestamp::from_millisecond(t_capture).unwrap_or_else(|err| {
        let now = Timestamp::now();
        error!("Invalid timestamp: {err}, using current time: {now}");
        now
    })
}
