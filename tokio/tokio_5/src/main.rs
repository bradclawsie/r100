use tokio::sync::mpsc;
use tokio::time::{Duration, Instant};
use tokio_5::consumer::collect_readings;
use tokio_5::producer::produce_reading;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let sensor_delays = [
        (1, Duration::from_millis(50)),
        (2, Duration::from_millis(100)),
        (3, Duration::from_millis(150)),
    ];

    let (tx, rx) = mpsc::channel(1);
    let mut set = tokio::task::JoinSet::new();

    let before = Instant::now();

    for sensor_delay in sensor_delays {
        let tx_this = tx.clone();
        set.spawn(async move {
            produce_reading(sensor_delay.0, sensor_delay.1, tx_this)
                .await
                .unwrap();
        });
    }
    drop(tx);

    let readings = collect_readings(rx, Duration::from_millis(500)).await;

    while let Some(res) = set.join_next().await {
        if res.is_err() {
            panic!("unable to join");
        }
    }

    eprintln!("{:?}", Instant::now() - before);
    eprintln!("{:?}", readings);
}
