use tokio::time::{Duration, Instant, sleep};
use tokio_2::sensor::{read_all_sensors, read_sensor};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    eprintln!("Assignment A.");
    eprintln!("Creating future.");
    let handle_a = tokio::spawn(read_sensor(1, Duration::from_millis(500)));
    eprintln!("Main going to sleep.");
    sleep(Duration::from_secs(2)).await;
    eprintln!("Main going await handle.");
    let reading_a = handle_a.await.unwrap();
    eprintln!("{}:{}", reading_a.sensor_id, reading_a.temperature);

    eprintln!("Assignment B.");
    let before_b = Instant::now();
    let _readings_b = read_all_sensors(vec![
        (1, Duration::from_millis(1000)),
        (2, Duration::from_millis(500)),
        (3, Duration::from_millis(750)),
    ])
    .await
    .unwrap();
    let after_b = Instant::now();
    assert!(after_b - before_b < Duration::from_millis(1100));
    eprintln!("Elapsed time: {:?}", after_b - before_b);
}
