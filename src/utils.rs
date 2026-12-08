use clap::{Parser, Subcommand};

#[derive(Subcommand)]
pub enum Commands {
    /// Create and start services
    Up {},
    /// Stop Services
    Down {},
    /// Status
    Status {
        /// Status of Containers or Services
        #[command(subcommand)]
        r#type: StatusSubCommand,
    },
    Prune {},
    /// Follow Service Logs
    Logs {},
}

#[derive(Subcommand)]
pub enum StatusSubCommand {
    /// Container Status
    Container {},
    /// Container Status
    Service {},
}
#[derive(Parser)]
#[command(arg_required_else_help = true)]
pub struct Args {
    /// Create and start services
    #[command(subcommand)]
    pub command: Option<Commands>,
    /// Provide File Path for Quadlet Compose
    #[arg(
        short,
        long,
        default_value = "./quadlet-compose.yaml",
        default_value = "./quadlet-compose.yml",
        default_value = "./compose.yaml",
        default_value = "./compose.yml"
    )]
    pub file_path: String,
}

pub const ROOTFULL_FILE_PATH: &str = "/etc/containers/systemd/";
pub const ROOTLESS_FILE_PATH: &str = "~/.config/containers/systemd/";
/*
  down        Stop and remove containers, networks
  remove      remove services, networks
  events      Receive real time events from containers **
  kill        Force stop service containers
  logs        View output from containers
  ls          List running compose projects
  pause       Pause services
  restart     Restart service containers
  up          Create and start containers
  version     Show the Docker Compose version information
  volumes     List volumes
  network     List network
*/
