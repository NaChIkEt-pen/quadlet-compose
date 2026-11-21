use std::process::Command;

use crate::commands::utils::Config;
use crate::commands::worker as shared_worker;

pub fn down_main(file_path: &str) {
    let config = match shared_worker::shared_worker_parser(file_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("PARSE ERROR: {e}");
            Config::default()
        }
    };

    for (service_name, _service_data) in &config.services {
        let out = Command::new("systemctl")
            .arg("--user")
            .arg("is-active")
            .arg(format!("{service_name}.service"))
            .output();
        match out {
            Ok(status) => {
                if !status.status.success() {
                    println!("{service_name} Already Stopped.");
                    return
                }
            }
            Err(e) => eprintln!("Error: {}", e),
        }
        if config.rootfull {
            let status = Command::new("systemctl")
                .arg("stop")
                .arg(&service_name)
                .status()
                .expect("Failed to stop service");

            if status.success() {
                println!("{service_name} Stopped successfully.");
            }
        } else {
            let status = Command::new("systemctl")
                .arg("--user")
                .arg("stop")
                .arg(&service_name)
                .status()
                .expect("Failed to stop service");

            if status.success() {
                println!("{service_name} Stopped successfully.");
            }
        }
    }
}
