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
