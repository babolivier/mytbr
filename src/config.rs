use std::fs;

use serde::Deserialize;

use crate::error::Error;

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub api_key: String,
    pub _store_location: String,
}

/// Read and parse the configuration file at the given path.
pub fn load_config_from_file(path: String) -> Result<Config, Error> {
    let file_content = fs::read_to_string(path)?;
    let config: Config = toml::from_str(&file_content)?;
    Ok(config)
}
