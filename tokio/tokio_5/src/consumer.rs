use crate::sensor::Reading;
use tokio::sync::mpsc;
use tokio::time::{Duration, sleep};

pub async fn collect_readings(
    mut rx: mpsc::Receiver<Reading>,
    processing_delay: Duration,
) -> Vec<Reading> {
    let mut readings = Vec::new();
    while let Some(reading) = rx.recv().await {
        readings.push(reading);
        sleep(processing_delay).await;
    }
    readings
}
