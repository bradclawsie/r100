use learn_23::pool::{SubmitError, WorkerPool};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;

#[test]
fn test_new() {
    let wp = WorkerPool::new(1);
    assert_eq!(wp.worker_count, 1);
}

#[test]
fn test_shutdown() {
    let completed: Arc<Mutex<u32>> = Arc::new(Mutex::new(0u32));
    let mut wp = WorkerPool::new(1);

    wp.shutdown();
    wp.shutdown(); // harmless

    let completed_clone = Arc::clone(&completed);
    assert!(wp.submit(move || {
        {
            let mut c = completed_clone.lock().unwrap();
            *c += 1;
        }
    }).is_err_and(|x| matches!(x, SubmitError::AlreadyShutdown)));
    let completed_check = Arc::clone(&completed);
    let c = completed_check.lock().unwrap();
    assert_eq!(*c, 0);
}

#[test]
fn test_run_one() {
    let completed: Arc<Mutex<u32>> = Arc::new(Mutex::new(0u32));
    let mut wp = WorkerPool::new(1);
    let completed_clone = Arc::clone(&completed);
    assert!(wp.submit(move || {
        {
            let mut c = completed_clone.lock().unwrap();
            *c += 1;
        }
    }).is_ok());

    wp.shutdown();

    {
        let completed_check = Arc::clone(&completed);
        let c = completed_check.lock().unwrap();
        assert_eq!(*c, 1);
    }
        
    let completed_clone2 = Arc::clone(&completed);
    assert!(wp.submit(move || {
        {
            let mut c = completed_clone2.lock().unwrap();
            *c += 1;
        }
    }).is_err_and(|x| matches!(x, SubmitError::AlreadyShutdown)));
    {
        let completed_check2 = Arc::clone(&completed);
        let c2 = completed_check2.lock().unwrap();
        assert_eq!(*c2, 1);
    }
}

#[test]
fn test_run_many() {
    let completed: Arc<Mutex<u32>> = Arc::new(Mutex::new(0u32));
    let mut wp = WorkerPool::new(2);
    let barrier = Arc::new(Barrier::new(2));

    let barrier_clone = Arc::clone(&barrier);
    let completed_clone = Arc::clone(&completed);
    assert!(wp.submit(move || {
        {
            let mut c = completed_clone.lock().unwrap();
            *c += 1;
        }
        barrier_clone.wait();
    }).is_ok());

    let barrier_clone2 = Arc::clone(&barrier);
    let completed_clone2 = Arc::clone(&completed);
    assert!(wp.submit(move || {
        {
            let mut c = completed_clone2.lock().unwrap();
            *c += 1;
        }
        barrier_clone2.wait();
    }).is_ok());

    let completed_clone3 = Arc::clone(&completed);
    assert!(wp.submit(move || {
        {
            thread::sleep(Duration::from_millis(300));
            let mut c = completed_clone3.lock().unwrap();
            *c += 1;
        }
    }).is_ok());

    wp.shutdown();

    {
        let completed_check = Arc::clone(&completed);
        let c = completed_check.lock().unwrap();
        assert_eq!(*c, 3);
    }
}

#[test]
fn test_drop() {
    let completed: Arc<Mutex<u32>> = Arc::new(Mutex::new(0u32));
    {
        let mut wp = WorkerPool::new(2);

        let completed_clone = Arc::clone(&completed);
        assert!(wp.submit(move || {
            {
                let mut c = completed_clone.lock().unwrap();
                *c += 1;
            }
        }).is_ok());

        let completed_clone2 = Arc::clone(&completed);
        assert!(wp.submit(move || {
            {
                let mut c = completed_clone2.lock().unwrap();
                *c += 1;
            }
        }).is_ok());
    }
    {
        let completed_check = Arc::clone(&completed);
        let c = completed_check.lock().unwrap();
        assert_eq!(*c, 2);
    }
}
