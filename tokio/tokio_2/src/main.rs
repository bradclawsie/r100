use tokio::time::{Duration, sleep};
use tokio_2::sensor::{read_sensor, read_all_sensors};

#[tokio::main(flavor = "current_thread")]
async fn main() {

    eprintln!("Assignment A.");
    eprintln!("Creating future.");
    let handle_a = tokio::spawn(
        read_sensor(1, Duration::from_millis(500))
    );
    eprintln!("Main going to sleep.");
    sleep(Duration::from_secs(2)).await;
    eprintln!("Main going await handle.");
    let reading_a = handle_a.await.unwrap();
    eprintln!("{}:{}", reading_a.sensor_id, reading_a.temperature);

    eprintln!("Assignment B.");
    let _readings_b = read_all_sensors(
        vec![
            (1, Duration::from_millis(1000)),
            (2, Duration::from_millis(500)),
            (3, Duration::from_millis(750)),
        ]
    ).await.unwrap();
}
