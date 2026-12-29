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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensor::Reading;
    use tokio::sync::mpsc;

    #[tokio::test]
    async fn test_produce_reading() {
        let sensor_delays = [(1, Duration::ZERO)];

        let (tx, mut rx) = mpsc::channel(1);
        let mut set = tokio::task::JoinSet::new();

        for sensor_delay in sensor_delays {
            let tx_this = tx.clone();
            set.spawn(async move {
                produce_reading(sensor_delay.0, sensor_delay.1, tx_this)
                    .await
                    .unwrap();
            });
        }
        drop(tx);

        let mut readings = Vec::new();
        while let Some(reading) = rx.recv().await {
            readings.push(reading);
        }

        assert_eq!(readings.len(), sensor_delays.len());
        assert_eq!(readings[0], Reading::new(1, 21.0));
    }

    #[tokio::test]
    async fn test_dropped_rx() {
        let sensor_delays = [(1, Duration::ZERO)];

        let (tx, _) = mpsc::channel(1);

        let mut set = tokio::task::JoinSet::new();

        for sensor_delay in sensor_delays {
            let tx_this = tx.clone();
            set.spawn(async move {
                assert!(
                    produce_reading(sensor_delay.0, sensor_delay.1, tx_this)
                        .await
                        .is_err()
                );
            });
        }
        drop(tx);
    }
}
