use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub services: HashMap<String, Service>,
    #[serde(default)]
    pub network: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Service {
    pub container_name: String,
    #[serde(default)]
    pub network: String,
    #[serde(default)]
    pub publish_port: String,
}
