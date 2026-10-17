use clap::Parser;

mod commands;
mod utils;

use crate::commands::down::down_main;
use crate::commands::status::status_main;
use crate::commands::up::up_main;
use utils::{Args, Commands};

fn main() {
    let args = Args::parse();

    match &args.command {
        Some(Commands::Up { file_path }) => up_main(file_path),
        Some(Commands::Down { file_path }) => down_main(file_path),
        Some(Commands::Status { file_path }) => status_main(file_path),
        None => {}
    }
}
