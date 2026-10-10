use crate::commands::utils::{Config, Service};
use std::error::Error;
use std::{fs, io, path::Path};

pub fn shared_worker_parser(file_path: &str) -> Result<Config, Box<dyn Error>> {
    let text = fs::read_to_string(file_path)?;
    let config: Config = serde_saphyr::from_str(&text)?;

    //     let rootfull = &config.rootfull;
    //     println!("{}", rootfull);
    //     for (name, svc) in &config.services {
    //         // if svc.container_name.is_empty() {
    //         //     return Err("container_name must not be empty".into());
    //         // }
    //         println!("{name} -> file = {}", svc.container_name);
    //         println!("{name} -> file = {}", svc.network);
    //
    //         for item in &svc.environment {
    //             for (key, value) in item {
    //                 println!("{} -> env = {}", key, value);
    //             }
    //             if let Some((key, value)) = item.get_key_value("puid") {
    //                 println!("{} -> env = {}", key, value);
    //                 println!("{} -> env = {}", key, value);
    //             }
    //         }
    //
    //         for item in &svc.labels {
    //             for (key, value) in item {
    //                 println!("{} -> env = {}", key, value);
    //             }
    //         }
    //
    //         for item in &svc.publish_port {
    //             println!("port_item->{}", item)
    //         }
    //
    //         for item in &svc.dns {
    //             println!("dns_item->{}", item)
    //         }
    //
    //         for item in &svc.volume {
    //             println!("volume_item->{}", item)
    //         }
    //
    //         println!("after->{}",svc.unit.after );
    //         println!("required->{}",svc.unit.requires );
    //     }
    //
    Ok(config)
}

pub fn shared_unit_builder(config: &Config, service: &Service) -> Result<String, Box<dyn Error>> {
    let mut res_string = String::new();

    let unit_data = &service.unit;

    let mut network_service = String::new();

    if !&config.network.is_empty() {
        let temp_n_w = format!("{}-network.service", &config.network);
        network_service.push_str(&temp_n_w);
    }

    if !unit_data.description.is_empty() {
        res_string.push_str("Description=");
        res_string.push_str(&unit_data.description);
        res_string.push_str("\n");
    }
    res_string.push_str("\n");

    if !unit_data.after.is_empty() {
        res_string.push_str("After=");
        if !unit_data.after.is_empty() {
            res_string.push_str(&network_service);
            res_string.push_str(" ");
        }
        res_string.push_str(&unit_data.after);
        res_string.push_str("\n");
    }
    res_string.push_str("\n");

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
        let temp_n_w = format!("Network={}", &config.network);
        res_string.push_str(&temp_n_w);
        res_string.push_str("\n\n");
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

    //Volume
    if !&service.volume.is_empty() {
        for v in &service.volume {
            let temp = format!("Volume={}", v);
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

    //Label
    if !&service.labels.is_empty() {
        for env in &service.labels {
            for (key, value) in env {
                let temp = format!("{}={}", key, value);
                let push = format!("Label={}", &temp);
                res_string.push_str(&push);
                res_string.push_str("\n");
            }
        }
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
    }else{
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
    }else{
        res_string.push_str("WantedBy=default.target");
        res_string.push_str("\n");
    }
    res_string.push_str("\n");
    Ok(res_string)
}

pub fn shared_file_writer(path: String, data: String) -> io::Result<()> {
    if let Some(parent) = Path::new(&path).parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, data)
}