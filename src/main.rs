use clap::Parser;

mod commands;
mod utils;

use crate::commands::down::down_main;
use crate::commands::status::status_main;
use crate::commands::up::up_main;
use utils::{Args, Commands, StatusSubCommand};

#[tokio::main]
async fn main() {
    let args = Args::parse();

    match &args.command {
        Some(Commands::Up { file_path }) => up_main(file_path).await,
        Some(Commands::Down { file_path }) => down_main(file_path),
        Some(Commands::Status { r#type }) => {
            match r#type {
                StatusSubCommand::Container { file_path } =>{
                    status_main(true, file_path).await
                }
                StatusSubCommand::Service { file_path } =>{
                    status_main(false, file_path).await
                }
            }
        },
        None => {}
    }
}
