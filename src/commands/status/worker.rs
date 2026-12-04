use chrono::prelude::*;
use podman_rest_client;
use pretty_table::prelude::*;
use std::collections::HashMap;
use std::process::Command;
use std::time::Duration;

use crate::commands::utils::Config;

pub async fn container_status(config: Config) {
    let mut table_data: Vec<Vec<String>> = Vec::new();
    table_data.push(vec!["Container Name".to_string(), "Status".to_string()]);

    let client = podman_rest_client::PodmanRestClient::new(podman_rest_client::Config::guess().await.unwrap())
    .await
    .unwrap();

    let containers = client
        .v5()
        .containers()
        .container_list_libpod(None)
        .await
        .unwrap();

    let mut container_map: HashMap<String, String> = HashMap::new();

    for item in &containers {
        let mut temp_name = String::new();
        if let Some(container_name_list) = &item.names {
            for i in container_name_list {
                temp_name = i.to_string();
            }
        }
        if let Some(container_state) = &item.state {
            container_map.insert(temp_name, container_state.to_string());
        }
    }

    for (_service_name, service_data) in &config.services {
        let mut temp_vec: Vec<String> = Vec::new();
        let container_name = &service_data.container_name.to_string();
        if let Some(status) = container_map.get(&service_data.container_name) {
            temp_vec.push(container_name.to_string());
            temp_vec.push(status.to_string());
        } else {
            temp_vec.push(container_name.to_string());
            temp_vec.push("Not Found".to_string());
        }
        table_data.push(temp_vec);
    }

    print_table!(table_data.clone());
}

pub async fn service_status(config: Config) {
    let mut table_data: Vec<Vec<String>> = Vec::new();
    table_data.push(vec![
        "Service Name".to_string(),
        "Status".to_string(),
        "Uptime".to_string(),
    ]);

    for (service_name, _service_data) in &config.services {
        let mut temp_vec: Vec<String> = Vec::new();
        let out = Command::new("systemctl")
            .arg("--user")
            .arg("is-active")
            .arg(format!("{service_name}.service"))
            .output();
        temp_vec.push(service_name.to_string());
        match out {
            Ok(temp) => {
                if temp.status.success() {
                    temp_vec.push("Running".to_string());
                    let local_timestamp = Local::now().timestamp();
                    let service_up_timestamp = Command::new("systemctl")
                        .arg("--user")
                        .arg("show")
                        .arg("--property=ExecMainStartTimestamp")
                        .arg(format!("{service_name}.service"))
                        .output();

                    let service_uptime: i64 = match service_up_timestamp {
                        Ok(time) => {
                            let stdout_string = String::from_utf8_lossy(&time.stdout);
                            let mut split_string_iter = stdout_string.split("=");
                            let timestamp: String = match split_string_iter.nth(1) {
                                Some(s) => s.trim().to_string(),
                                None => "".to_string(),
                            };
                            let trimmed = timestamp.trim();
                            let without_tz = trimmed
                                .rsplit_once(' ')
                                .map(|(dt, _tz)| dt)
                                .unwrap_or(trimmed);
                            NaiveDateTime::parse_from_str(without_tz, "%a %Y-%m-%d %T")
                                .ok()
                                .and_then(|naive| Local.from_local_datetime(&naive).single())
                                .map(|dt| dt.timestamp())
                                .unwrap_or_else(|| {
                                    eprintln!("Failed to parse service timestamp: {timestamp}");
                                    local_timestamp // yields 0 uptime instead of garbage
                                })
                        }
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            local_timestamp
                        }
                    };
                    let diff = (local_timestamp - service_uptime).max(0) as u64;
                    temp_vec
                        .push(humantime::format_duration(Duration::from_secs(diff)).to_string());
                } else {
                    temp_vec.push("Stopped".to_string());
                    temp_vec.push("0".to_string());
                }
            }
            Err(e) => eprintln!("Error: {}", e),
        }
        table_data.push(temp_vec);
    }
    print_table!(table_data.clone());
}
