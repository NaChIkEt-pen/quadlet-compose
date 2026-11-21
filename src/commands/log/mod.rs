use crate::commands::utils::Config;
use crate::commands::worker as shared_worker;

mod worker;
use worker::service_log_fetcher;

use tokio::task::JoinSet;

pub async fn log_main(file_path: &str) {
    let config = match shared_worker::shared_worker_parser(file_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("PARSE ERROR: {e}");
            Config::default()
        }
    };

    let mut set = JoinSet::new();

    for (service_name, _service_data) in &config.services {
        let service_name = service_name.clone();

        set.spawn(async move { service_log_fetcher(&service_name).await });
    }

    while let Some(result) = set.join_next().await {
        match result {
            Ok(Ok(())) => {}
            Ok(Err(e)) => eprintln!("service failed: {e}"),
            Err(e) => eprintln!("task panicked: {e}"),
        }
    }
}
