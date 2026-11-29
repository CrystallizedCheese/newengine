
mod server;
mod server_helper;
mod client;
mod packet;

use clap::{Parser, ValueEnum};

use crate::{client::Client, server::Server};


#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(value_name = "App type")]
    cli_type: AppType,
    #[arg(short, long, value_name = "IP to connect to (required for client)")]
    address: Option<String>,
    #[arg(short, long, value_name = "Name of client or server")]
    name: Option<String>,
}
#[derive(ValueEnum, Clone)]
pub enum AppType {
    Server,
    Client, 
}
fn main() -> Result<(), String> {
    ctrlc::set_handler(handle_user_terminate)
        .expect("Failed to set Ctrl C handler!");
    let args = Args::parse();
    match args.cli_type {
        AppType::Server => {
            Server::run(args.name.unwrap_or("Server".to_string()))
                .map_err(|err| err.to_string())?;
        }
        AppType::Client => {
            Client::run(
                args.name.unwrap_or(
                "placeholder".to_string()), 
                args.address.ok_or("Invalid address supplied!")?
            ).map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}
fn handle_user_terminate() {
    println!("\nEXITING!");
    std::process::exit(0);
}