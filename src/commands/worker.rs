use std::error::Error;
use std::{fs, io, path::Path};

use podman_rest_client::v5::models::NetworkCreateRequest;

use crate::commands::utils::{Config, HealthCheck, Service};

pub fn shared_worker_parser(file_path: &str) -> Result<Config, Box<dyn Error>> {
    let text = fs::read_to_string(file_path)?;
    let config: Config = serde_saphyr::from_str(&text)?;

    Ok(config)
}

pub async fn shared_unit_builder(
    config: &Config,
    service: &Service,
) -> Result<String, Box<dyn Error>> {
    let mut res_string = String::new();

    let unit_data = &service.unit;

    let mut network_service = String::new();

    if !&config.network.is_empty() {
        for nw in &config.network {
            let nw_c_r = NetworkCreateRequest {
                name: Some(nw.to_string()),
                ..Default::default()
            };
            create_network(config.rootfull.clone(), nw_c_r).await;
            let temp_n_w = format!("{}-network.service", nw);
            network_service.push_str(&temp_n_w);
            network_service.push_str(" ");
        }
    }

    if !unit_data.description.is_empty() {
        res_string.push_str("Description=");
        res_string.push_str(&unit_data.description);
        res_string.push_str("\n");
    }

    if !unit_data.after.is_empty() {
        res_string.push_str("After=");
        if !unit_data.after.is_empty() {
            res_string.push_str(&network_service);
            res_string.push_str(" ");
        }
        res_string.push_str(&unit_data.after);
        res_string.push_str("\n");
    }

    if !unit_data.requires.is_empty() {
        res_string.push_str("Requires=");
        if !unit_data.after.is_empty() {
            res_string.push_str(&network_service);
            res_string.push_str(" ");
        }
        res_string.push_str(&unit_data.requires);
    }
    res_string.push_str("\n\n");
    Ok(res_string)
}

pub fn shared_container_builder(
    config: &Config,
    service: &Service,
) -> Result<String, Box<dyn Error>> {
    let mut res_string = String::new();

    //Network
    if !&config.network.is_empty() {
        for nw in &config.network {
            let temp_n_w = format!("Network={}", nw);
            res_string.push_str(&temp_n_w);
            res_string.push_str("\n");
        }
        res_string.push_str("\n");
    }

    //ContainerName
    if !&service.container_name.is_empty() {
        let temp = format!("ContainerName={}", &service.container_name);
        res_string.push_str(&temp);
        res_string.push_str("\n\n");
    }

    //Image
    if !&service.image.is_empty() {
        let temp = format!("Image={}", &service.image);
        res_string.push_str(&temp);
        res_string.push_str("\n\n");
    }

    //Pull
    if !&service.pull.is_empty() {
        let temp = format!("Pull={}", &service.pull);
        res_string.push_str(&temp);
        res_string.push_str("\n\n");
    }

    //Exec
    if !&service.exec.is_empty() {
        let temp = format!("Exec={}", &service.exec);
        res_string.push_str(&temp);
        res_string.push_str("\n\n");
    }

    //Volume
    if !&service.volume.is_empty() {
        for v in &service.volume {
            let temp = format!("Volume={}", v);
            res_string.push_str(&temp);
            res_string.push_str("\n");
        }
        res_string.push_str("\n");
    }

    //PublishPort
    if !&service.publish_port.is_empty() {
        for v in &service.publish_port {
            let temp = format!("PublishPort={}", v);
            res_string.push_str(&temp);
            res_string.push_str("\n");
        }
        res_string.push_str("\n");
    }
    //DNS
    if !&service.dns.is_empty() {
        for v in &service.dns {
            let temp = format!("DNS={}", v);
            res_string.push_str(&temp);
            res_string.push_str("\n");
        }
        res_string.push_str("\n");
    }

    //Environment
    if !&service.environment.is_empty() {
        for env in &service.environment {
            for (key, value) in env {
                let temp = format!("{}={}", key, value);
                let push = format!("Environment={}", &temp);
                res_string.push_str(&push);
                res_string.push_str("\n");
            }
        }
        res_string.push_str("\n");
    }

    //Environment File
    if !&service.environment_file.is_empty() {
        let push = format!("EnvironmentFile={}", &service.environment_file);
        res_string.push_str(&push);
        res_string.push_str("\n");
    }

    let security_label_disable_flag = &service.security_label_disable;
    //SecurityLabelDisable
    if *security_label_disable_flag {
        let push = format!("SecurityLabelDisable={}", &service.security_label_disable);
        res_string.push_str(&push);
        res_string.push_str("\n");
    }

    let no_new_privileges_flag = &service.no_new_privileges;
    //NoNewPrivileges
    if *no_new_privileges_flag {
        let push = format!("NoNewPrivileges={}", &service.no_new_privileges);
        res_string.push_str(&push);
        res_string.push_str("\n");
    }

    //Label
    if !&service.labels.is_empty() {
        for env in &service.labels {
            for (key, value) in env {
                let temp = format!("{}={}", key, value);
                let push = format!("Label='{}'", &temp);
                res_string.push_str(&push);
                res_string.push_str("\n");
            }
        }
        res_string.push_str("\n");
    }
    let healthcheckgflag = &service.healthcheck.is_some();
    if *healthcheckgflag {
        let healthcheck_data = match healthcheck_builder(&service.healthcheck) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("PARSE ERROR: {e}");
                "".to_string()
            }
        };
        res_string.push_str(&healthcheck_data);
        res_string.push_str("\n");
    }

    Ok(res_string)
}

pub fn shared_service_unit_builder(service: &Service) -> Result<String, Box<dyn Error>> {
    let mut res_string = String::new();

    let service_data = &service.service;

    if !service_data.restart.is_empty() {
        res_string.push_str("Restart=");
        res_string.push_str(&service_data.restart);
        res_string.push_str("\n");
    } else {
        res_string.push_str("Restart=always");
        res_string.push_str("\n");
    }
    res_string.push_str("\n");
    Ok(res_string)
}

pub fn shared_install_unit_builder(service: &Service) -> Result<String, Box<dyn Error>> {
    let mut res_string = String::new();

    let install_data = &service.install;

    if !install_data.wantedby.is_empty() {
        res_string.push_str("WantedBy=");
        res_string.push_str(&install_data.wantedby);
        res_string.push_str("\n");
    } else {
        res_string.push_str("WantedBy=default.target");
        res_string.push_str("\n");
    }
    res_string.push_str("\n");
    Ok(res_string)
}

pub fn healthcheck_builder(health_check: &Option<HealthCheck>) -> Result<String, Box<dyn Error>> {
    let mut res_string = String::new();
    if let Some(hc) = health_check {
        //HealthCmd
        if !&hc.test.is_empty() {
            let temp = format!("HealthCmd={}", &hc.test);
            res_string.push_str(&temp);
            res_string.push_str("\n\n");
        }
        //HealthInterval
        if !&hc.interval.is_empty() {
            let temp = format!("HealthInterval={}", &hc.interval);
            res_string.push_str(&temp);
            res_string.push_str("\n\n");
        }
        //HealthTimeout
        if !&hc.timeout.is_empty() {
            let temp = format!("HealthTimeout={}", &hc.timeout);
            res_string.push_str(&temp);
            res_string.push_str("\n\n");
        }
        //HealthRetries
        if !&hc.retries.is_empty() {
            let temp = format!("HealthRetries={}", &hc.retries);
            res_string.push_str(&temp);
            res_string.push_str("\n\n");
        }
        //HealthRetries
        if !&hc.start_period.is_empty() {
            let temp = format!("HealthStartPeriod={}", &hc.start_period);
            res_string.push_str(&temp);
            res_string.push_str("\n\n");
        }
    }
    Ok(res_string)
}
pub fn shared_file_writer(path: String, data: String) -> io::Result<()> {
    if let Some(parent) = Path::new(&path).parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, data)
}

async fn create_network(rootfull: bool, nw_create_req: NetworkCreateRequest) {
    let socket_path = if rootfull {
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
    let _temp = client.v5().network_create(nw_create_req).await;
}
