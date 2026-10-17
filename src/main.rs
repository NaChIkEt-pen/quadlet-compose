use clap::Parser;
use crate::commands::up::{up_main};
mod commands;
mod utils;
use utils::{Args, Commands};

fn main() {
    let args = Args::parse();
    
    match &args.command {
        Some(Commands::Up { file_path }) => {
            // print!("{}", file_path);
            up_main(file_path)
        }
        Some(Commands::Down { file_path }) => {
            print!("{}", file_path);
        }
        Some(Commands::Status { file_path }) => {
            print!("{}", file_path);
        }
        None => {
            // println!("There was no subcommand given");
            
        }
    }
}
