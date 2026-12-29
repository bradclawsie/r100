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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::producer::produce_reading;
    use crate::sensor::{Reading, read_sensor};
    use tokio::sync::mpsc;
    use tokio::time::Duration;

    #[tokio::test]
    async fn test_empty_chan() {
        let (_, mut rx) = mpsc::channel(1);
        rx.close();
        assert!(collect_readings(rx, Duration::ZERO).await.is_empty());
    }

    #[tokio::test]
    async fn test_readings() {
        let sensor_delays = [
            (1, Duration::ZERO),
            (2, Duration::ZERO),
            (3, Duration::ZERO),
        ];

        let (tx, rx) = mpsc::channel(1);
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

        let readings = collect_readings(rx, Duration::ZERO).await;

        while let Some(res) = set.join_next().await {
            assert!(res.is_ok());
        }

        let expected: Vec<Reading> = vec![
            Reading::new(1, 21.0),
            Reading::new(2, 22.0),
            Reading::new(3, 23.0),
        ];
        assert_eq!(readings.len(), expected.len());
        for reading in &expected {
            assert!(readings.contains(reading));
        }
    }

    #[tokio::test]
    async fn test_collect_readings() {
        let sensor_delays = [
            (1, Duration::ZERO),
            (2, Duration::ZERO),
            (3, Duration::ZERO),
        ];

        let (tx, rx) = mpsc::channel(1);
        let mut set = tokio::task::JoinSet::new();

        for sensor_delay in sensor_delays {
            let tx_this = tx.clone();
            set.spawn(async move {
                assert!(
                    tx_this
                        .send(read_sensor(sensor_delay.0, sensor_delay.1).await)
                        .await
                        .is_ok()
                );
            });
        }
        drop(tx);

        let readings = collect_readings(rx, Duration::ZERO).await;

        while let Some(res) = set.join_next().await {
            assert!(res.is_ok());
        }

        let expected: Vec<Reading> = vec![
            Reading::new(1, 21.0),
            Reading::new(2, 22.0),
            Reading::new(3, 23.0),
        ];
        assert_eq!(readings.len(), expected.len());
        for reading in &expected {
            assert!(readings.contains(reading));
        }
    }
}
