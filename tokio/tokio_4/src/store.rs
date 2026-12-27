use crate::sensor::Reading;

#[derive(Default)]
pub struct ReadingStore {
    readings: std::sync::Mutex<Vec<Reading>>,
}

impl ReadingStore {
    pub fn new() -> Self {
        Self {
            readings: std::sync::Mutex::new(Vec::new()),
        }
    }

    pub fn insert(&self, reading: Reading) {
        let mut readings = self.readings.lock().expect("lock for insert");
        readings.push(reading);
    }

    pub fn snapshot(&self) -> Vec<Reading> {
        self.readings.lock().expect("lock for snapshot").clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensor::{Reading, read_sensor};
    use tokio::time::Duration;

    #[tokio::test]
    async fn test_store() {
        let rs = ReadingStore::new();

        assert!(rs.snapshot().is_empty());

        rs.insert(read_sensor(1, Duration::ZERO).await);

        let mut snapshot = rs.snapshot();
        assert_eq!(
            snapshot,
            vec![Reading {
                sensor_id: 1,
                temperature: 21.0
            }]
        );

        snapshot.push(Reading {
            sensor_id: 2,
            temperature: 22.0,
        });

        assert_eq!(
            rs.snapshot(),
            vec![Reading {
                sensor_id: 1,
                temperature: 21.0
            }]
        );

        let sensor_delay: [(u32, Duration); 3] = [
            (2, Duration::from_millis(1000)),
            (3, Duration::from_millis(500)),
            (4, Duration::from_millis(750)),
        ];

        let rs = std::sync::Arc::new(ReadingStore::new());
        let mut set = tokio::task::JoinSet::new();
        for item in sensor_delay {
            let rs_ref = std::sync::Arc::clone(&rs);
            set.spawn(async move { rs_ref.insert(read_sensor(item.0, item.1).await) });
        }

        while let Some(res) = set.join_next().await {
            if res.is_err() {
                panic!("unable to join");
            }
        }

        assert_eq!(rs.snapshot().len(), 3);
    }
}
