use clap::Parser;

mod ren;

mod net;

mod game_object;
mod debug;
mod game_manager;
mod uuid_generator;
mod msgtypes;


fn main() -> Result<(), String> {
    ctrlc::set_handler(handle_user_terminate)
        .expect("Failed to set Ctrl C handler!");
    let args = net::args::Args::parse();
    match args.cli_type {
        net::args::AppType::Server => {
            game_manager::GameManager::start_as_server(
                args.name.unwrap_or("Server".to_string())
            );
        }
        net::args::AppType::Client => {
            game_manager::GameManager::start_as_client(
                args.name.unwrap_or("127.0.0.1".to_string()), 
                args.address.expect("No address supplied!")
            );
        }
    }
    Ok(())
}
fn handle_user_terminate() {
    std::process::exit(0);
}