use podman_rest_client;
use std::process::Command;
use pretty_table::prelude::*;
use std::collections::HashMap;

use crate::commands::utils::Config;

pub async fn container_status(config: Config) {
    let mut table_data: Vec<Vec<String>> = Vec::new();
    table_data.push(vec!["Container Name".to_string(), "Status".to_string()]);

    let socket_path = if config.rootfull {
        "unix:///run/podman/podman.sock".to_string()
    } else {
        "unix:///run/user/1000/podman/podman.sock".to_string()
    };

    let client = podman_rest_client::PodmanRestClient::new(podman_rest_client::Config {
        uri: socket_path,
        identity_file: None,
    })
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
        }else{
            temp_vec.push(container_name.to_string());
            temp_vec.push("Not Found".to_string());
        }
        table_data.push(temp_vec);
    }

    print_table!(table_data.clone());
}

pub async fn service_status(config: Config) {
    let mut table_data: Vec<Vec<String>> = Vec::new();
    table_data.push(vec!["Service Name".to_string(), "Status".to_string()]);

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
                } else {
                    temp_vec.push("Stopped".to_string());
                }
            }
            Err(e) => eprintln!("Error: {}", e),
        }
        table_data.push(temp_vec);
    }
    print_table!(table_data.clone());
}
