mod worker;
use crate::commands::utils::Config;
use crate::commands::worker as shared_worker;
use crate::utils::{ROOTFULL_FILE_PATH, ROOTLESS_FILE_PATH};
use std::path::Path;

pub fn up_main(file_path: &str) {
    let config = match shared_worker::shared_worker_parser(file_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("PARSE ERROR: {e}");
            Config::default()
        }
    };

    for (service_name, service_data) in &config.services {
        let mut service_file_content = String::new();

        println!("Building {service_name}");
        service_file_content.push_str("[Unit]\n");
        let unit_data = match shared_worker::shared_unit_builder(&config, &service_data) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("PARSE ERROR: {e}");
                "".to_string()
            }
        };
        service_file_content.push_str(&unit_data);

        service_file_content.push_str("[Container]\n");
        let container_data = match shared_worker::shared_container_builder(&config, &service_data) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("PARSE ERROR: {e}");
                "".to_string()
            }
        };
        service_file_content.push_str(&container_data);

        service_file_content.push_str("[Service]\n");
        let service_unit_data = match shared_worker::shared_service_unit_builder(&service_data) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("PARSE ERROR: {e}");
                "".to_string()
            }
        };
        service_file_content.push_str(&service_unit_data);

        service_file_content.push_str("[Install]\n");
        let install_unit_data = match shared_worker::shared_install_unit_builder(&service_data) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("PARSE ERROR: {e}");
                "".to_string()
            }
        };
        service_file_content.push_str(&install_unit_data);
        
        if config.rootfull {
            let path = format!("{ROOTFULL_FILE_PATH}/{service_name}.container");
            match shared_worker::shared_file_writer(path, service_file_content) {
                Ok(()) => println!("File written successfully"),
                Err(e) => eprintln!("Failed to write file: {e}"),
            }
        } else {
            let path = format!("{ROOTLESS_FILE_PATH}/{service_name}.container");
            let expanded_path = shellexpand::tilde(&path);
            let path = Path::new(&expanded_path.as_ref()).to_string_lossy().into_owned();
            match shared_worker::shared_file_writer(path, service_file_content) {
                Ok(()) => println!("File written successfully"),
                Err(e) => eprintln!("Failed to write file: {e}"),
            }
        }
    }
}
