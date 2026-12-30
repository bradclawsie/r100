use crate::command::Command;
use crate::sensor::Reading;
use std::collections::HashMap;
use tokio::sync::mpsc;

pub async fn run_manager(mut rx: mpsc::Receiver<Command>) -> HashMap<u32, Reading> {
    let mut readings = HashMap::new();

    while let Some(command) = rx.recv().await {
        match command {
            Command::Record { reading, reply } => {
                _ = readings.insert(reading.sensor_id, reading);
                if let Err(e) = reply.send(()) {
                    eprintln!("{:?}", e);
                    continue;
                }
            }
            Command::Get { sensor_id, reply } => {
                if let Err(e) = reply.send(readings.get(&sensor_id).cloned()) {
                    eprintln!("{:?}", e);
                }
            }
        }
    }

    readings
}
