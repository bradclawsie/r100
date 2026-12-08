use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

pub struct QueueState<T> {
    q: VecDeque<T>,
    capacity: usize,
    closed: bool,
}

impl<T> QueueState<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            q: VecDeque::new(),
            capacity,
            closed: false,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PushError<T> {
    AtCapacity{rejected: T},
    Closed{rejected: T},
}

pub struct SharedQueue<T> {
    shared: Arc<(Mutex<QueueState<T>>, Condvar)>,
}

impl<T> Clone for SharedQueue<T> {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

impl<T> SharedQueue<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            shared: Arc::new(
                (Mutex::new(QueueState::new(capacity)), Condvar::new()),
            ),
        }
    }

    pub fn len(&self) -> usize {
        let (lock, cvar) = &*self.shared;
        let qs = lock.lock().unwrap();
        qs.q.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    
    pub fn push(&self, item: T) -> Result<(), PushError<T>> {
        let (lock, cvar) = &*self.shared;
        let mut qs = lock.lock().unwrap();
        if qs.closed {
            return Err(PushError::Closed{rejected:item});
        }
        while qs.q.len() == qs.capacity && !qs.closed {
            qs = cvar.wait(qs).unwrap();
        }
        if qs.closed {
            return Err(PushError::Closed{rejected:item});
        }
        qs.q.push_back(item);
        cvar.notify_one();
        Ok(())
    }

    pub fn pop(&self) -> Option<T> {
        let (lock, cvar) = &*self.shared;
        let mut qs = lock.lock().unwrap();
        while qs.q.is_empty() && !qs.closed {
            qs = cvar.wait(qs).unwrap();
        }
        qs.q.pop_front()
    }

    pub fn close(&self) {
        let (lock, cvar) = &*self.shared;
        let mut qs = lock.lock().unwrap();
        if qs.closed {
            return;
        }
        qs.closed = true;
        cvar.notify_all();
    }
}
