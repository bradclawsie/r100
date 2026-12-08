use learn_25::sharedqueue::{SharedQueue, PushError};
use std::thread;
use std::sync::{Arc, Mutex};

#[test]
fn test_new() {
    let _ = SharedQueue::<u32>::new(1);
    assert!(true);
}

#[test]
fn test_push_pop() {
    let sq = SharedQueue::<u32>::new(2);
    assert!(sq.push(4).is_ok());
    assert!(sq.push(5).is_ok());
    assert_eq!(sq.push(6), Err(PushError::AtCapacity{rejected: 6}));
    assert!(sq.pop().is_some_and(|x| x == 4));
    assert!(sq.pop().is_some_and(|x| x == 5));
    sq.close();
    sq.close(); // does nothing
    assert_eq!(sq.push(6), Err(PushError::Closed{rejected: 6}));
    assert!(sq.pop().is_none());
}

#[test]
fn test_after_close() {
    let sq = SharedQueue::<u32>::new(2);
    assert!(sq.push(4).is_ok());
    assert!(sq.push(5).is_ok());
    sq.close();
    assert_eq!(sq.len(), 2); // items remain available
    assert_eq!(sq.push(6), Err(PushError::Closed{rejected: 6}));
}

#[test]
fn test_multiple() {
    let sq = SharedQueue::<u32>::new(5);
    let mut handles = Vec::new();
    let collected = Arc::new(Mutex::new(Vec::<u32>::new()));

    for i in 1..=5 {
        let sq_pop = sq.clone();
        let collected_clone = Arc::clone(&collected);
        let handle = thread::spawn(move || {
            let popped = sq_pop.pop();
            assert!(popped.is_some());
            {
                let mut c = collected_clone.lock().unwrap();
                c.push(popped.unwrap());
            }
        });
        handles.push(handle);
    }
    
    for i in 1..=5 {
        let sq_push = sq.clone();
        let handle = thread::spawn(move || {
            assert!(sq_push.push(i).is_ok());
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }

    sq.close();
    let collected_verify = collected.lock().unwrap();
    assert_eq!(collected_verify.len(), 5);

}
