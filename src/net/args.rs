use clap::{Parser, ValueEnum};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(value_name = "App type")]
    pub cli_type: AppType,
    #[arg(short, long, help = "IP to connect to (required for client)")]
    pub address: Option<String>,
    #[arg(short, long, help = "Name of client or server")]
    pub name: Option<String>,
}
#[derive(ValueEnum, Clone)]
pub enum AppType {
    Server,
    Client, 
}