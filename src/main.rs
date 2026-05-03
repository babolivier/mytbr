use clap::Parser;
use env_logger::Env;

use crate::book_handler::BookHandler;

mod book_handler;
mod config;
mod error;
mod web;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    config_file: String,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let args = Args::parse();

    // Default the log level to "info".
    let env = Env::default().default_filter_or("info");
    env_logger::init_from_env(env);

    let cfg = match config::load_config_from_file(args.config_file) {
        Ok(cfg) => cfg,
        Err(err) => panic!("error parsing config: {err}"),
    };

    log::info!("Parsed config");

    let handler = BookHandler::new(cfg.api_key);

    web::run_http_server(handler).await
}
