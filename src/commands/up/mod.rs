mod worker;
use crate::commands::utils::Config;
use crate::commands::worker as shared_worker;

pub fn up_main(file_path: &str) {
    let config = match shared_worker::shared_worker_parser(file_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("PARSE ERROR: {e}");
            Config::default()
        }
    };
    
    for (service_name, service_data) in &config.services{
        let mut service_file_content = String::new();
        
        println!("Building {service_name}");
        let unit_data = match shared_worker::shared_unit_builder(&config, &service_data) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("PARSE ERROR: {e}");
                "".to_string()
            }
        };
        service_file_content.push_str(&unit_data);
        
        
        // println!("{}", unit_data);
        // let container_data = match shared_worker::shared_container_builder(&config) {
        //     Ok(data) => data,
        //     Err(e) => {
        //         eprintln!("PARSE ERROR: {e}");
        //         "".to_string()
        //     }
        // };

        
        // if config.rootfull{
        //     fs::write("/rfoutput.txt", service_file_content);
        // }else{
        //     fs::write("./rloutput.txt", service_file_content);
        // }
    }

}
