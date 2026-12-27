use std::sync::Arc;
use tokio::time::{Duration, Instant};
use tokio_4::bus::SensorBus;
use tokio_4::sensor::read_sensor;
use tokio_4::store::ReadingStore;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let sensor_delay: [(u32, Duration); 3] = [
        (1, Duration::from_millis(1000)),
        (2, Duration::from_millis(500)),
        (3, Duration::from_millis(750)),
    ];

    // Assignment A.
    eprintln!("Assignment A.");
    let rs = Arc::new(ReadingStore::new());
    let mut set_a = tokio::task::JoinSet::new();

    for item in sensor_delay {
        let rs_ref = Arc::clone(&rs);
        set_a.spawn(async move { rs_ref.insert(read_sensor(item.0, item.1).await) });
    }

    let before_a = Instant::now();
    while let Some(res) = set_a.join_next().await {
        if res.is_err() {
            panic!("unable to join");
        }
    }
    eprintln!("Elapsed: {:?}", Instant::now() - before_a);
    eprintln!("Snapshot: {:?}", rs.snapshot());

    // Assignment B.
    eprintln!("Assignment B.");
    let sb = Arc::new(SensorBus::new());
    let mut set_b = tokio::task::JoinSet::new();

    for item in sensor_delay {
        let sb_ref = Arc::clone(&sb);
        set_b.spawn(async move { sb_ref.read(item.0, item.1).await });
    }

    let before_b = Instant::now();
    while let Some(res) = set_b.join_next().await {
        if res.is_err() {
            panic!("unable to join");
        }
    }
    eprintln!("Elapsed: {:?}", Instant::now() - before_b);
    eprintln!("Completed: {:?}", sb.completed().await);
}
