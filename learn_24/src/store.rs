use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone)]
pub struct Store {
    m: Arc<RwLock<HashMap<String, String>>>,
}

impl Store {
    pub fn new() -> Self {
        Self {
            m: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn len(&self) -> usize {
        let map = self.m.read().unwrap();
        map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let map = self.m.read().unwrap();
        map.get(key).cloned()
    }
    
    pub fn set(&self, key: String, val: String) -> Option<String> {
        let mut map = self.m.write().unwrap();
        map.insert(key, val)
    }

    pub fn delete(&self, key: &str) -> Option<String> {
        let mut map = self.m.write().unwrap();
        map.remove(key)
    }

    pub fn compare_and_set(&self, key: &str, expected: Option<&str>, new_value: String) -> bool {
        let mut map = self.m.write().unwrap();

        match (map.get(key), expected) {
            (None, None) => {
                map.insert(key.to_string(), new_value);
                return true;
            },
            (None, _) => {
                return false;
            },
            (Some(x), None) => {
                return false;
            },
            (Some(x), Some(y)) => {
                if x == y {
                    map.insert(key.to_string(), new_value);
                    return true;
                } else {
                    return false;
                }
            }
        }
    }
}
