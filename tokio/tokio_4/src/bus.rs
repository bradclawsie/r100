use crate::sensor::{Reading, read_sensor};
use tokio::sync::Mutex;
use tokio::time::Duration;

pub struct SensorBus {
    completed: Mutex<Vec<u32>>,
}

impl Default for SensorBus {
    fn default() -> Self {
        Self::new()
    }
}

impl SensorBus {
    pub fn new() -> Self {
        Self {
            completed: Mutex::new(Vec::new()),
        }
    }

    pub async fn read(&self, sensor_id: u32, delay: Duration) -> Reading {
        eprintln!("Sensor {} is requesting bus access.", sensor_id);
        let mut completed = self.completed.lock().await;
        eprintln!("Bus lock acquired.");
        let reading = read_sensor(sensor_id, delay).await;
        completed.push(sensor_id);
        reading
    }

    pub async fn completed(&self) -> Vec<u32> {
        self.completed.lock().await.clone()
    }
}

pub struct StdSensorBus {
    completed: std::sync::Mutex<Vec<u32>>,
}

impl Default for StdSensorBus {
    fn default() -> Self {
        Self::new()
    }
}

impl StdSensorBus {
    pub fn new() -> Self {
        Self {
            completed: std::sync::Mutex::new(Vec::new()),
        }
    }

    pub async fn read(&self, sensor_id: u32, delay: Duration) -> Reading {
        eprintln!("Sensor {} is requesting bus access.", sensor_id);
        let mut completed = self.completed.lock().unwrap();
        eprintln!("Bus lock acquired.");
        let reading = read_sensor(sensor_id, delay).await;
        completed.push(sensor_id);
        reading
    }

    pub async fn completed(&self) -> Vec<u32> {
        self.completed.lock().unwrap().clone()
    }
}
