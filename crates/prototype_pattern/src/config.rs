#[derive(Clone)]
struct Config {
    settings: String,
    version: String,
}

impl Config {
    fn new(settings: &str, version: &str) -> Self {
        Config {
            settings: settings.to_string(),
            version: version.to_string(),
        }
    }

    fn update_settings(&mut self, new_settings: &str) {
        self.settings = new_settings.to_string();
    }
}

#[test]
fn test_config() {
    let original_config = Config::new("Default Setting", "v1.0");
    let mut cloned_config = original_config.clone();
    cloned_config.update_settings("Updated Settings");
    println!(
        "Original Config: {}(Version: {})",
        original_config.settings, original_config.version
    );
    println!(
        "Cloned Config: {}(Version: {})",
        cloned_config.settings, cloned_config.version
    );
}
