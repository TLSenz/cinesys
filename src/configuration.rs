use std::error::Error;

use config::{Config, ConfigError};

use crate::domain::confguration::Settings;

pub fn get_config() -> Result<Settings, ConfigError> {
    let args: Vec<String> = std::env::args().collect();
    let mode = match args[1].as_str() {
        "production" => "production.yaml",
        "development" => "development.yaml",
        _ => "local.yaml",
    };

    let config_file_path = std::env::current_exe().expect("Could not get Current Dir").join(mode);
    let settings: Config  = config::Config::builder().add_source(config::File::from(config_file_path)).build()?;
    settings.try_deserialize::<Settings>()
