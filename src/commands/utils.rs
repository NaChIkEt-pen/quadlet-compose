use derive_more::Display;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn rootfull_default() -> bool {
    false
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

fn networks_from_one_or_many<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(match OneOrMany::deserialize(deserializer)? {
        OneOrMany::One(s) => vec![s],
        OneOrMany::Many(v) => v,
    })
}

#[derive(Default, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default = "rootfull_default")]
    pub rootfull: bool,

    pub services: HashMap<String, Service>,

    #[serde(default, deserialize_with = "networks_from_one_or_many")]
    pub network: Vec<String>,
}

#[derive(Display, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum MultiValue {
    Integer(i64),
    String(String),
    Bool(bool),
}

// #[derive(Display, Debug, Deserialize, Serialize)]
// #[serde(untagged)]
// pub enum LabelsValue {
//     Integer(i64),
//     String(String),
//     Bool(bool)
// }

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct UnitValue {
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub after: String,
    #[serde(default)]
    pub requires: String,
}

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct ServiceValue {
    // #[serde(default)]
    // pub r#type: String,
    #[serde(default)]
    pub restart: String,
}

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct InstallValue {
    #[serde(default)]
    pub wantedby: String,
}

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct HealthCheck {
    #[serde(default)]
    pub test: String,
    #[serde(default)]
    pub interval: String,
    #[serde(default)]
    pub timeout: String,
    #[serde(default)]
    pub retries: String,
    #[serde(default)]
    pub start_period: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub unit: UnitValue,
    pub image: String,
    pub container_name: String,
    #[serde(default)]
    pub publish_port: Vec<String>,
    #[serde(default)]
    pub volume: Vec<String>,
    #[serde(default)]
    pub dns: Vec<String>,
    #[serde(default)]
    pub labels: Vec<HashMap<String, MultiValue>>,
    #[serde(default)]
    pub environment: Vec<HashMap<String, MultiValue>>,
    #[serde(default)]
    pub environment_file: String,
    pub service: ServiceValue,
    #[serde(default)]
    pub install: InstallValue,
    #[serde(default)]
    pub pull: String,
    #[serde(default)]
    pub exec: String,
    #[serde(default)]
    pub healthcheck: Option<HealthCheck>,
    #[serde(default)]
    pub security_label_disable: bool,
    #[serde(default)]
    pub no_new_privileges: bool,
}
