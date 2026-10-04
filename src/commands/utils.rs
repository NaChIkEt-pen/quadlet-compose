use derive_more::Display;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn rootfull_default() -> bool {
    false
}

#[derive(Default, Debug, Deserialize, Serialize)]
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
pub enum EnvValue {
    Integer(i64),
    String(String),
}

#[derive(Display, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum LabelsValue {
    String(String),
}

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct UnitValue {
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub after: String,
    #[serde(default)]
    pub requires: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    #[serde(default)]
    pub unit: UnitValue,
    pub image: String,
    pub container_name: String,
    #[serde(default)]
    pub network: String,
    #[serde(default)]
    pub publish_port: Vec<String>,
    #[serde(default)]
    pub volume: Vec<String>,
    #[serde(default)]
    pub dns: Vec<String>,
    #[serde(default)]
    pub labels: Vec<HashMap<String, LabelsValue>>,
    #[serde(default)]
    pub environment: Vec<HashMap<String, EnvValue>>,
}
