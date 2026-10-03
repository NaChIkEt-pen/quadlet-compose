use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use derive_more::Display;


fn rootfull_default() -> bool {
    false
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default = "rootfull_default")]
    pub rootfull: bool,

    pub services: HashMap<String, Service>,

    #[serde(default)]
    pub network: String,
}

#[derive(Display, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum EnvValue{
    Integer(i64),
    String(String),
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Service {
    pub image: String,
    pub container_name: String,
    #[serde(default)]
    pub network: String,
    #[serde(default)]
    pub publish_port: String,
    #[serde(default)]
    pub environment:  Vec<HashMap<String, EnvValue>>,
}
