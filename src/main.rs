mod api;
mod auth;
mod cli;
mod config;
mod error;
mod output;
mod plan;
mod queue;
mod scrobble;
mod session;

use clap::Parser;
use cli::{Cli, Commands};
use error::Result;

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    dotenvy::dotenv().ok();
    let cli = Cli::parse();
    let verbose = cli.verbose;
    let json = cli.json;
    let common = cli.common();
    match cli.command {
        Commands::Auth => auth::authenticate(verbose).await,
        Commands::Session { clear } => session::manage(clear, json).await,
        Commands::Config => cli::show_config(json).await,
        Commands::Track(args) => scrobble::track(args, common).await,
        Commands::Album(args) => scrobble::album(args, common).await,
        Commands::Artist(args) => scrobble::artist(args, common).await,
        Commands::Random(args) => scrobble::random(args, common).await,
        Commands::Queue(args) => queue::manage(args, common).await,
        Commands::Lookup(args) => api::lookup(args).await,
    }
}
