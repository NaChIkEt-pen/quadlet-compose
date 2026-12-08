use clap::Parser;

mod commands;
mod utils;

use crate::commands::down::down_main;
use crate::commands::log::log_main;
use crate::commands::prune::prune_main;
use crate::commands::status::status_main;
use crate::commands::up::up_main;
use utils::{Args, Commands, StatusSubCommand};

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let file_path = &args.file_path;
    match &args.command {
        Some(Commands::Up {}) => up_main(file_path).await,
        Some(Commands::Down {}) => down_main(file_path),
        Some(Commands::Status { r#type }) => match r#type {
            StatusSubCommand::Container {} => status_main(true, file_path).await,
            StatusSubCommand::Service {} => status_main(false, file_path).await,
        },
        Some(Commands::Prune {}) => prune_main().await,
        Some(Commands::Logs {}) => {
            tokio::select! {
                _ = log_main(file_path) => {}
                _ = tokio::signal::ctrl_c() => {
                    //
                }
            }
        }
        None => {}
    }
}
