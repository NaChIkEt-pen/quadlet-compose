use podman_rest_client;
use std::collections::HashMap;

use crate::commands::utils::Config;
use crate::commands::worker as shared_worker;

#[tokio::main]
pub async fn status_main(file_path: &str) {
    let config = match shared_worker::shared_worker_parser(file_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("PARSE ERROR: {e}");
            Config::default()
        }
    };

    let client = podman_rest_client::PodmanRestClient::new(podman_rest_client::Config {
        uri: "unix:///run/user/1000/podman/podman.sock".to_string(),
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
        if let Some(status) = container_map.get(&service_data.container_name) {
            println!("{} -> {}",&service_data.container_name, status);
        }
    }
}
