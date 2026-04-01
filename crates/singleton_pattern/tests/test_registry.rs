#[cfg(test)]
mod test_registry {
    use singleton_pattern::registry::{ConfigManager, Registry};

    use std::sync::Arc;
    #[test]
    fn test_1() {
        let registry = Arc::new(Registry::new());
        let config_manager = Arc::new(ConfigManager);
        registry.registry_instance("config".to_string(), config_manager);

        if let Some(_instance) = registry.get_instance("config") {
            println!("ConfigManager instance retrieved");
        }
    }
}
