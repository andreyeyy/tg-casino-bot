use serde::{Serialize, Deserialize};
use std::{fs, sync::OnceLock};


#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub gain_min_wait_time_hours: u64,
    pub gain_max_wait_time_hours: u64,
    pub max_deletion_queue_size: usize,
    pub deletion_time_seconds: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            gain_min_wait_time_hours: 7,
            gain_max_wait_time_hours: 10,
            max_deletion_queue_size: 10_000,
            deletion_time_seconds: 60,
        }
    }
}

static CONFIG: OnceLock<Config> = OnceLock::new();


/// Get the global config from config.toml
pub fn get() -> &'static Config {
    CONFIG.get_or_init(|| {

        let config_path = crate::parent_directory().join("config.toml");

        let text = match fs::read_to_string(&config_path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                log::info!("No config.toml found, creating new");
                let config = Config::default();

                if let Ok(text) = toml::to_string_pretty(&config) {
                    let _ = fs::write(&config_path, text);
                }

                return config;
            }
            Err(_) => return Config::default(),
        };

        log::info!("Retrieved config from {}", config_path.display());
        toml::from_str(&text).unwrap_or_default()
    })
}
