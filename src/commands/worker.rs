use crate::commands::utils::Config;
use std::error::Error;

pub fn shared_worker_parser(file_path: &str) -> Result<Config, Box<dyn Error>> {
    let text = std::fs::read_to_string(file_path)?;
    let config: Config = serde_saphyr::from_str(&text)?;

    let rootfull = &config.rootfull;
    println!("{}", rootfull);
    for (name, svc) in &config.services {
        // if svc.container_name.is_empty() {
        //     return Err("container_name must not be empty".into());
        // }
        println!("{name} -> file = {}", svc.container_name);
        println!("{name} -> file = {}", svc.network);

        for item in &svc.environment {
            for (key, value) in item {
                println!("{} -> env = {}", key, value);
            }
            if let Some((key, value)) = item.get_key_value("puid") {
                println!("{} -> env = {}", key, value);
                println!("{} -> env = {}", key, value);
            }
        }

        for item in &svc.labels {
            for (key, value) in item {
                println!("{} -> env = {}", key, value);
            }
        }

        for item in &svc.publish_port {
            println!("port_item->{}", item)
        }

        for item in &svc.dns {
            println!("dns_item->{}", item)
        }

        for item in &svc.volume {
            println!("volume_item->{}", item)
        }
        
        println!("after->{}",svc.unit.after );
        println!("required->{}",svc.unit.requires );
    }
    Ok(config)
}
