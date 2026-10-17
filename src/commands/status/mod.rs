use crate::commands::utils::Config;
use crate::commands::worker as shared_worker;

mod worker;
pub use worker::{container_status, service_status};

#[tokio::main]
pub async fn status_main(is_container: bool, file_path: &str) {
    let config = match shared_worker::shared_worker_parser(file_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("PARSE ERROR: {e}");
            Config::default()
        }
    };
    if is_container{
        container_status(config).await;    
    }else{
        service_status(config).await;
    }
}
