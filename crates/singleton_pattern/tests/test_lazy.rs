#[cfg(test)]
mod test_lazy {
    use std::sync::Mutex;

    use singleton_pattern::{ConfigManager, config::CONFIG_MANGER};

    #[test]
    fn test_1() {
        assert!(
            CONFIG_MANGER.set(Mutex::new(ConfigManager::new())).is_ok(),
            "CONFIG_MANAGER 已经被初始化"
        );
        let mut config_manager = CONFIG_MANGER.get().unwrap().lock().unwrap();
        config_manager.set_setting(
            "database_url".to_string(),
            "postgres://lockhost".to_string(),
        );

        let config_manager = CONFIG_MANGER.get().unwrap().lock().unwrap();
        if let Some(db_url) = config_manager.get_setting("database_url") {
            println!("Database URL: {}", db_url);
        }
    }
}
