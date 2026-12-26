use tokio::time::{Duration, sleep};

#[derive(Debug, Clone, PartialEq)]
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

#[derive(Debug, PartialEq)]
pub enum SensorError {
    Unavailable(u32),
}

pub async fn read_sensor(sensor_id: u32, delay: Duration) -> Reading {
    eprintln!("Begin reading sensor {}.", sensor_id);
    sleep(delay).await;
    eprintln!("Complete reading sensor {}.", sensor_id);
    Reading::new(sensor_id, sensor_id as f64 + 20.0)
}

pub async fn read_sensor_checked(sensor_id: u32, delay: Duration) -> Result<Reading, SensorError> {
    eprintln!("Begin reading sensor {}.", sensor_id);
    sleep(delay).await;
    if sensor_id == 0 {
        eprintln!("Error on sensor {}", sensor_id);
        return Err(SensorError::Unavailable(sensor_id));
    }
    let temperature = sensor_id as f64 + 20.0;
    eprintln!("Read temperature {} for sensor {}", temperature, sensor_id);
    Ok(Reading::new(sensor_id, temperature))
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
    async fn test_read_valid_sensor() {
        assert_eq!(
            read_sensor_checked(1, Duration::ZERO).await,
            Ok(Reading {
                sensor_id: 1,
                temperature: 21.0,
            },)
        );
    }

    #[tokio::test]
    async fn test_read_zero_sensor() {
        assert_eq!(
            read_sensor_checked(0, Duration::ZERO).await,
            Err(SensorError::Unavailable(0))
        );
    }

    #[tokio::test]
    async fn test_join() {
        let vs = [
            (1, Duration::ZERO),
            (0, Duration::ZERO),
            (3, Duration::ZERO),
        ];

        assert_eq!(
            tokio::join!(
                read_sensor_checked(vs[0].0, vs[0].1),
                read_sensor_checked(vs[1].0, vs[1].1),
                read_sensor_checked(vs[2].0, vs[2].1),
            ),
            (
                Ok(Reading {
                    sensor_id: 1,
                    temperature: 21.0,
                }),
                Err(SensorError::Unavailable(0)),
                Ok(Reading {
                    sensor_id: 3,
                    temperature: 23.0,
                }),
            )
        );
    }

    #[tokio::test]
    async fn test_try_join_success() {
        let vs = [(1, Duration::ZERO), (3, Duration::ZERO)];

        assert_eq!(
            tokio::try_join!(
                read_sensor_checked(vs[0].0, vs[0].1),
                read_sensor_checked(vs[1].0, vs[1].1),
            ),
            Ok((
                Reading {
                    sensor_id: 1,
                    temperature: 21.0,
                },
                Reading {
                    sensor_id: 3,
                    temperature: 23.0,
                }
            )),
        );
    }

    #[tokio::test]
    async fn test_try_join_error() {
        let vs = [(1, Duration::ZERO), (0, Duration::ZERO)];

        assert_eq!(
            tokio::try_join!(
                read_sensor_checked(vs[0].0, vs[0].1),
                read_sensor_checked(vs[1].0, vs[1].1),
            ),
            Err(SensorError::Unavailable(0)),
        );
    }
}
