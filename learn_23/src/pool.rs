use crossbeam_channel::{unbounded, Sender, Receiver};
use std::thread;

pub type Job = Box<dyn FnOnce() + Send + 'static>;

pub enum SubmitError {
    AlreadyShutdown,
}

pub struct WorkerPool {
    pub worker_count: usize,
    workers: Vec<thread::JoinHandle<()>>,
    sender: Option<Sender<Job>>,
}

impl WorkerPool {
    pub fn new(worker_count: usize) -> Self {
        let (sender, receiver): (Sender<Job>, Receiver<Job>) = unbounded();

        let mut workers: Vec<thread::JoinHandle<()>> = Vec::with_capacity(worker_count);
        for worker in 0..worker_count {
            let rx = receiver.clone();
            workers.push(thread::spawn(move || {
                for job in rx {
                    println!("worker {worker} has taken a job");
                    job();
                    println!("worker {worker} has completed a job");
                }
                println!("worker {worker} is finished");
            }));
        }
        
        Self {
            worker_count,
            workers,
            sender: Some(sender),
        }
    }

    pub fn submit<F>(&self, job: F) -> Result<(), SubmitError>
    where
        F: FnOnce() + Send + 'static
    {
        match &self.sender {
            None => return Err(SubmitError::AlreadyShutdown),
            Some(sender) => {
                sender.send(Box::new(job)).unwrap();
                return Ok(());
            },
        }
    }

    pub fn shutdown(&mut self) {
        if self.sender.is_some() {
            drop(self.sender.take());
        }
        for worker in self.workers.drain(..) {
            worker.join().unwrap();
        }
    }
}

impl Drop for WorkerPool {
    fn drop(&mut self) {
        self.shutdown()
    }
}
