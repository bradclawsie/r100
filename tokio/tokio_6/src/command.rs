use crate::sensor::Reading;
use tokio::sync::oneshot;

pub enum Command {
    Record {
        reading: Reading,
        reply: oneshot::Sender<()>,
    },
    Get {
        sensor_id: u32,
        reply: oneshot::Sender<Option<Reading>>,
    },
}
