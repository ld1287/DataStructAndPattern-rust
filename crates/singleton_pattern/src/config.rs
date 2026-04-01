// use lazy_static::lazy_static;
use once_cell::sync::OnceCell;
// use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, RwLock};

/// 管理全局应用程序的配置管理器，单例模式
pub struct ConfigManager {
    settings: HashMap<String, String>,
}

impl ConfigManager {
    pub fn new() -> Self {
        ConfigManager {
            settings: HashMap::new(),
        }
    }

    /// 返回全局唯一的 ConfigManager 实例（线程安全）
    /// 互斥锁，在写操作较少的场景使用
    pub fn get_instance_mutex() -> Arc<Mutex<ConfigManager>> {
        // OnceLock 保证只初始化一次，且无需 unsafe
        static INSTANCE_MUTEX: OnceLock<Arc<Mutex<ConfigManager>>> = OnceLock::new();
        INSTANCE_MUTEX
            .get_or_init(|| Arc::new(Mutex::new(ConfigManager::new())))
            .clone()
    }
    /// 需要频繁的读写操作下,使用RwLock 读写锁
    pub fn get_instance_rwlock() -> Arc<RwLock<ConfigManager>> {
        static INSTANCE_RWLOCK: OnceLock<Arc<RwLock<ConfigManager>>> = OnceLock::new();
        INSTANCE_RWLOCK
            .get_or_init(|| Arc::new(RwLock::new(ConfigManager::new())))
            .clone()
    }

    pub fn get_setting(&self, key: &str) -> Option<String> {
        self.settings.get(key).cloned()
    }

    pub fn set_setting(&mut self, key: String, value: String) {
        self.settings.insert(key, value);
    }
}
impl Default for ConfigManager {
    fn default() -> Self {
        Self::new()
    }
}

// lazy_static! {
//     static ref CONFIG_MANAGER: Mutex<ConfigManager> = Mutex::new(ConfigManager::new());
// }

pub static CONFIG_MANGER: OnceCell<Mutex<ConfigManager>> = OnceCell::new();
