#[cfg(test)]
mod tests {
    use singleton_pattern::ConfigManager;
    use std::sync::Arc;
    #[test]
    fn test_singleton_same_instance() {
        let inst1 = ConfigManager::get_instance_mutex();
        let inst2 = ConfigManager::get_instance_mutex();
        // 两次获取的是同一个 Arc，指针地址相同
        assert!(Arc::ptr_eq(&inst1, &inst2));
        let rw1 = ConfigManager::get_instance_rwlock();
        let rw2 = ConfigManager::get_instance_rwlock();
        // 两次获取的是同一个 Arc，指针地址相同
        assert!(Arc::ptr_eq(&rw1, &rw2));
    }

    #[test]
    fn test_set_and_get_setting() {
        let instance = ConfigManager::get_instance_mutex();
        {
            let mut config = instance.lock().unwrap();
            config.set_setting("theme".to_string(), "dark".to_string());
        }
        let config = instance.lock().unwrap();
        assert_eq!(config.get_setting("theme"), Some("dark".to_string()));
        assert_eq!(config.get_setting("missing"), None);
    }
    #[test]
    fn test_mutex() {
        let config = ConfigManager::get_instance_mutex();
        {
            let mut config_manager = config.lock().unwrap();
            config_manager.set_setting(
                "database_url".to_string(),
                "postgres://localhost".to_string(),
            );
        }
        {
            let config_manager = config.lock().unwrap();
            if let Some(db_url) = config_manager.get_setting("database_url") {
                println!("Database URL:{}", db_url);
            }
        }
    }
    #[test]
    fn test_rwlock() {
        let config = ConfigManager::get_instance_rwlock();
        {
            let mut config_manager = config.write().unwrap();
            config_manager.set_setting(
                "database_url".to_string(),
                "postgres://lockhost".to_string(),
            );
        }
        {
            let config_manager = config.read().unwrap();
            if let Some(db_url) = config_manager.get_setting("database_url") {
                println!("Database URL:{}", db_url);
            }
        }
    }
}
