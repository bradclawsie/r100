use tokio::time::{Duration, sleep};

#[derive(Debug, PartialEq)]
pub struct Reading {
    pub sensor_id: u32,
    pub temperature: f64,
}

impl Reading {
    pub fn new(sensor_id: u32, temperature: f64) -> Self {
        Self {
            sensor_id,
            temperature,
        }
    }
}

pub async fn read_sensor(sensor_id: u32, delay: Duration) -> Reading {
    eprintln!("Begin reading sensor {}.", sensor_id);
    sleep(delay).await;
    eprintln!("Complete reading sensor {}.", sensor_id);
    Reading::new(sensor_id, sensor_id as f64 + 20.0)
}

pub async fn read_all_sensors(
    sensors: Vec<(u32, Duration)>,
) -> Result<Vec<Reading>, tokio::task::JoinError> {
    let mut handles = Vec::new();

    for pair in &sensors {
        handles.push(tokio::spawn(read_sensor(pair.0, pair.1)));
    }

    let mut readings = Vec::new();
    for handle in handles {
        readings.push(handle.await?);
    }

    Ok(readings)
}

#[cfg(test)]
mod tests {
    use super::*;

    use tokio::time::Instant;

    #[tokio::test]
    async fn test_read_sensor() {
        eprintln!("Creating future.");
        let future = read_sensor(1, Duration::from_millis(500));
        eprintln!("Future created.");
        eprintln!("Awaiting future.");
        let reading = future.await;
        eprintln!("{}:{}", reading.sensor_id, reading.temperature);
        assert_eq!(
            reading,
            Reading {
                sensor_id: 1,
                temperature: 21.0
            }
        );
    }

    #[tokio::test]
    async fn test_read_sensor_duration() {
        let before1 = Instant::now();
        let reading1 = read_sensor(1, Duration::from_millis(100)).await;
        let after1 = Instant::now();

        assert_eq!(reading1.sensor_id, 1);
        assert_eq!(reading1.temperature, 21.0);
        assert!(after1 - before1 >= Duration::from_millis(100));

        let before5 = Instant::now();
        let reading5 = read_sensor(5, Duration::from_millis(20)).await;
        let after5 = Instant::now();

        assert_eq!(reading5.sensor_id, 5);
        assert_eq!(reading5.temperature, 25.0);
        assert!(after5 - before5 >= Duration::from_millis(20));
    }

    #[tokio::test]
    async fn test_assignnent_c() {
        let name = String::from("temperature sensor");

        let handle = tokio::spawn(async move {
            println!("{}", name);
        });

        handle.await.expect("Task failed");
    }

    #[tokio::test]
    async fn test_read_all_sensors_empty() {
        assert!(read_all_sensors(vec![]).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_read_all_sensors_many() {
        let readings = read_all_sensors(vec![
            (1, Duration::from_millis(100)),
            (2, Duration::from_millis(50)),
            (3, Duration::from_millis(75)),
        ])
        .await
        .unwrap();
        assert_eq!(
            readings,
            vec![
                Reading::new(1, 21.0),
                Reading::new(2, 22.0),
                Reading::new(3, 23.0),
            ],
        )
    }
}
