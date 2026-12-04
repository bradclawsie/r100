use learn_24::store::Store;
use rand::RngExt;
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;

#[test]
fn test_len() {
    let s = Store::new();
    assert_eq!(s.len(), 0);
    assert!(s.is_empty());
}

#[test]
fn test_set() {
    let s = Store::new();
    assert!(s.is_empty());
    assert!(s.set("k".to_string(), "v".to_string()).is_none());
    assert!(!s.is_empty());
    assert_eq!(s.len(), 1);
    assert!(s.set("k".to_string(), "y".to_string()).is_some_and(|x| x == "v".to_string()));
    assert_eq!(s.len(), 1);
}

#[test]
fn test_get() {
    let s = Store::new();
    assert!(s.get("k").is_none());
    assert!(s.set("k".to_string(), "v".to_string()).is_none());
    assert!(s.get("k").is_some_and(|x| x == "v".to_string()));
}

#[test]
fn test_delete() {
    let s = Store::new();
    assert!(s.delete("k").is_none());
    assert!(s.set("k".to_string(), "v".to_string()).is_none());
    assert!(s.get("k").is_some_and(|x| x == "v".to_string())); 
    assert!(s.delete("k").is_some_and(|x| x == "v".to_string()));
    assert!(s.delete("k").is_none());
    assert!(s.get("k").is_none());
}

#[test]
fn test_compare_and_set() {
    let s = Store::new();

    // current missing, expected = None -> insert new val, return true
    assert!(s.compare_and_set("k", None, "v".to_string()));
    assert_eq!(s.len(), 1);
    assert!(s.get("k").is_some_and(|x| x == "v".to_string()));

    // current missing, expected = Some(y) -> do nothing, return false
    assert!(!s.compare_and_set("k2", Some("y"), "v".to_string()));
    assert_eq!(s.len(), 1);
    assert!(s.get("k2").is_none());

    // current found as x, expected = Some(x) -> replace value, return true
    assert!(s.compare_and_set("k", Some("v"), "v2".to_string()));
    assert_eq!(s.len(), 1);
    assert!(s.get("k").is_some_and(|x| x == "v2".to_string()));

    // current found as x, expected = Some(y) -> do nothing, return false
    assert!(!s.compare_and_set("k", Some("y"), "v3".to_string()));
    assert_eq!(s.len(), 1);
    assert!(s.get("k").is_some_and(|x| x == "v2".to_string()));

    // current found as x, expected = None -> do nothing, return false
    assert!(!s.compare_and_set("k", Some("y"), "v4".to_string()));
    assert_eq!(s.len(), 1);
    assert!(s.get("k").is_some_and(|x| x == "v2".to_string()));    
}

#[test]
fn test_multiple_readers() {
    let s = Store::new();

    let mut set_handles = Vec::new();
    for i in 1..10 {
        let s = s.clone();
        let handle = thread::spawn(move || {
            let mut rng = rand::rng();
            let millis = rng.random_range(50..=200);
            thread::sleep(Duration::from_millis(millis));
            assert!(s.set(i.to_string(), i.to_string()).is_none());
        });
        set_handles.push(handle);
    }
    for handle in set_handles {
        handle.join().unwrap();
    }
    assert_eq!(s.len(), 9);

    let mut get_handles = Vec::new();
    for _ in 1..10 {
        let s = s.clone();
        let handle = thread::spawn(move || {
            let mut rng = rand::rng();
            let millis = rng.random_range(50..=200);
            let k: i32 = rng.random_range(1..10);
            thread::sleep(Duration::from_millis(millis));
            assert!(s.get(&k.to_string()).is_some_and(|x| x == k.to_string()));
        });
        get_handles.push(handle);
    }
    for handle in get_handles {
        handle.join().unwrap();
    }
}

#[test]
fn test_multiple_updates() {
    let s = Store::new();
    
    assert!(s.set("k".to_string(), "v".to_string()).is_none());
    let barrier = Arc::new(Barrier::new(2));
    let completed: Arc<Mutex<u32>> = Arc::new(Mutex::new(0u32));
    let mut handles = Vec::new();

    for i in 1..=2 {
        let barrier_clone = Arc::clone(&barrier);
        let completed_clone = Arc::clone(&completed);
        let s = s.clone();
        let handle = thread::spawn(move || {
            barrier_clone.wait();
            let success = s.compare_and_set(
                "k",
                Some("v"),
                i.to_string());
            if success {
                let mut c = completed_clone.lock().unwrap();
                *c += 1;
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(*completed.lock().unwrap(), 1);
}
