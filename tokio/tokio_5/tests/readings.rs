use tokio::sync::mpsc;
use tokio::time::Duration;
use tokio_5::consumer::collect_readings;
use tokio_5::producer::produce_reading;
use tokio_5::sensor::Reading;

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
async fn test_dropped_tx() {
    let sensor_delays = [
        (1, Duration::ZERO),
        (2, Duration::ZERO),
        (3, Duration::ZERO),
    ];

    let (tx, rx) = mpsc::channel(3);

    for sensor_delay in sensor_delays {
        let tx_this = tx.clone();
        produce_reading(sensor_delay.0, sensor_delay.1, tx_this)
            .await
            .unwrap();
    }
    drop(tx);

    let readings = collect_readings(rx, Duration::ZERO).await;

    let expected: Vec<Reading> = vec![
        Reading::new(1, 21.0),
        Reading::new(2, 22.0),
        Reading::new(3, 23.0),
    ];

    assert_eq!(readings, expected);
}
