use std::sync::Arc;
use tokio::time::{Duration, Instant};
use tokio_4::sensor::read_sensor;
use tokio_4::store::ReadingStore;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let sensor_delay: [(u32, Duration); 3] = [
        (1, Duration::from_millis(1000)),
        (2, Duration::from_millis(500)),
        (3, Duration::from_millis(750)),
    ];

    let rs = Arc::new(ReadingStore::new());
    let mut set = tokio::task::JoinSet::new();

    for j in 0..=2 {
        let rs_ref = Arc::clone(&rs);
        set.spawn(
            async move { rs_ref.insert(read_sensor(sensor_delay[j].0, sensor_delay[j].1).await) },
        );
    }

    let before = Instant::now();
    while let Some(res) = set.join_next().await {
        if res.is_err() {
            panic!("unable to join");
        }
    }
    eprintln!("Elapsed: {:?}", Instant::now() - before);
    eprintln!("Snapshot: {:?}", rs.snapshot());
}
