use tokio::time::{Duration, sleep};

#[derive(Debug, PartialEq)]
pub struct Reading {
    pub sensor_id: u32,
    pub temperature: f64,
}

impl Reading {
    pub fn new(sensor_id: u32, temperature: f64) -> Self {
        Self{
            sensor_id,
            temperature,
        }
    } 
}

pub async fn read_sensor(
    sensor_id: u32,
    delay: Duration,
) -> Reading {
    sleep(delay).await;
    Reading::new(sensor_id, 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    use tokio::time::Instant;

    #[tokio::test]
    async fn test_read_sensor() {
        let before = Instant::now();
        let reading = read_sensor(1,Duration::from_millis(100)).await;
        let after = Instant::now();
        
        assert_eq!(reading.sensor_id, 1);
        assert_eq!(reading.temperature, 20.0);
        assert!(after - before >= Duration::from_millis(100));
    }
}
