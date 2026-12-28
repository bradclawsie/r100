use crate::sensor::{Reading, read_sensor};
use tokio::sync::mpsc;
use tokio::time::Duration;

pub async fn produce_reading(
    sensor_id: u32,
    delay: Duration,
    tx: mpsc::Sender<Reading>,
) -> Result<(), mpsc::error::SendError<Reading>> {
    tx.send(read_sensor(sensor_id, delay).await).await
}
