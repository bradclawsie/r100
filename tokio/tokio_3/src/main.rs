use tokio::time::{Duration, Instant};
use tokio_3::sensor::{SensorError, read_sensor, read_sensor_checked};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    eprintln!("Assignment A.");
    let vs_a = [
        (1, Duration::from_millis(1000)),
        (2, Duration::from_millis(500)),
        (3, Duration::from_millis(750)),
    ];

    let before_a_seq = Instant::now();
    for v in &vs_a {
        eprintln!("{:?}", read_sensor(v.0, v.1).await);
    }
    let elapsed_a_seq = Instant::now() - before_a_seq;
    eprintln!("{:?}", elapsed_a_seq);

    let before_a_join = Instant::now();
    let (reading_a_0, reading_a_1, reading_a_2) = tokio::join!(
        read_sensor(vs_a[0].0, vs_a[0].1),
        read_sensor(vs_a[1].0, vs_a[1].1),
        read_sensor(vs_a[2].0, vs_a[2].1),
    );
    let elapsed_a_join = Instant::now() - before_a_join;
    eprintln!("{:?}", elapsed_a_join);
    eprintln!("{:?}", reading_a_0);
    eprintln!("{:?}", reading_a_1);
    eprintln!("{:?}", reading_a_2);

    eprintln!("Assignment C.");
    eprintln!("Assignment C with join.");
    let vs_c = [
        (1, Duration::from_millis(1000)),
        (0, Duration::from_millis(200)),
        (3, Duration::from_millis(1500)),
    ];

    let before_c_join = Instant::now();
    let (reading_c_join_0, reading_c_join_1, reading_c_join_2) = tokio::join!(
        read_sensor_checked(vs_c[0].0, vs_c[0].1),
        read_sensor_checked(vs_c[1].0, vs_c[1].1),
        read_sensor_checked(vs_c[2].0, vs_c[2].1),
    );
    let elapsed_c_join = Instant::now() - before_c_join;
    eprintln!("{:?}", elapsed_c_join);
    eprintln!("{:?}", reading_c_join_0);
    eprintln!("{:?}", reading_c_join_1);
    eprintln!("{:?}", reading_c_join_2);

    eprintln!("Assignment C with try_join.");
    let before_c_try_join = Instant::now();
    match tokio::try_join!(
        read_sensor_checked(vs_c[0].0, vs_c[0].1),
        read_sensor_checked(vs_c[1].0, vs_c[1].1),
        read_sensor_checked(vs_c[2].0, vs_c[2].1),
    ) {
        Ok((reading_c_try_join_0, reading_c_try_join_1, reading_c_try_join_2)) => {
            let elapsed_c_try_join = Instant::now() - before_c_try_join;
            eprintln!("{:?}", reading_c_try_join_0);
            eprintln!("{:?}", reading_c_try_join_1);
            eprintln!("{:?}", reading_c_try_join_2);
            eprintln!("{:?}", elapsed_c_try_join);
        }
        Err(SensorError::Unavailable(sensor_id)) => {
            eprintln!("Err: {}", sensor_id);
            let elapsed_c_try_join = Instant::now() - before_c_try_join;
            eprintln!("{:?}", elapsed_c_try_join);
        }
    }
}
