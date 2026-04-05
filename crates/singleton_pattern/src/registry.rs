use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub trait Singleton {}

// 单例模式实现的注册表
pub struct Registry {
    instances: Mutex<HashMap<String, Arc<dyn Singleton>>>,
}

impl Registry {
    pub fn new() -> Self {
        Registry {
            instances: Mutex::new(HashMap::new()),
        }
    }
    pub fn get_instance(&self, key: &str) -> Option<Arc<dyn Singleton>> {
        let instances = self.instances.lock().unwrap();
        instances.get(key).cloned()
    }
    pub fn registry_instance(&self, key: String, instance: Arc<dyn Singleton>) {
        let mut instances = self.instances.lock().unwrap();
        instances.insert(key, instance);
    }
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}
pub struct ConfigManager;
impl Singleton for ConfigManager {}
