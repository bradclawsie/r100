use tokio::time::Duration;
use tokio_1::sensor::{read_sensor};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    eprintln!("Creating future.");
    let future = read_sensor(1, Duration::from_millis(500));
    eprintln!("Future created.");
    eprintln!("Awaiting future.");
    let reading = future.await;
    eprintln!("{}:{}", reading.sensor_id, reading.temperature);
}
