use crate::config::Config;
use crate::error::Result;
use crate::output;
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Serialize;

#[derive(Parser)]
#[command(name = "lfas", version, about = "Versatile Last.fm scrobbling CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
    #[arg(long, global = true)]
    pub verbose: bool,
    #[arg(long, global = true)]
    pub quiet: bool,
    #[arg(long, global = true)]
    pub json: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    Auth,
    Session {
        #[arg(long)]
        clear: bool,
    },
    Config,
    Track(TrackArgs),
    Album(AlbumArgs),
    Artist(ArtistArgs),
    Random(RandomArgs),
    Queue(QueueArgs),
    Lookup(LookupArgs),
}

#[derive(Args)]
pub struct CommonArgs {
    #[arg(long)]
    pub dry_run: bool,
    #[arg(long)]
    pub yes: bool,
    #[arg(long, default_value = "60")]
    pub delay: u64,
    #[arg(long, value_enum, default_value = "backdated")]
    pub timestamp: TimestampMode,
    #[arg(long)]
    pub seed: Option<u64>,
    #[arg(long)]
    pub start_timestamp: Option<i64>,
}

#[derive(Clone, ValueEnum)]
pub enum TimestampMode {
    Current,
    Backdated,
    Fixed,
}

#[derive(Args)]
pub struct TrackArgs {
    #[arg(short = 'a', long)]
    pub artist: Option<String>,
    #[arg(short = 't', long)]
    pub track: Option<String>,
    #[arg(short = 'l', long)]
    pub album: Option<String>,
    #[arg(short = 'c', long, default_value = "1")]
    pub count: u32,
    #[arg(long)]
    pub preview: bool,
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Args)]
pub struct AlbumArgs {
    #[arg(short = 'a', long)]
    pub artist: Option<String>,
    #[arg(short = 'l', long)]
    pub album: Option<String>,
    #[arg(long)]
    pub tracks: Vec<u32>,
    #[arg(long, default_value = "1")]
    pub repetitions: u32,
    #[arg(long)]
    pub shuffle: bool,
    #[arg(long)]
    pub preview: bool,
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Args)]
pub struct ArtistArgs {
    #[arg(short = 'a', long)]
    pub artist: Option<String>,
    #[arg(long, default_value = "20")]
    pub count: usize,
    #[arg(long)]
    pub track: Option<String>,
    #[arg(long)]
    pub shuffle: bool,
    #[arg(long)]
    pub unique: bool,
    #[arg(long)]
    pub preview: bool,
    #[arg(long, default_value = "50")]
    pub limit: u32,
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Args)]
pub struct RandomArgs {
    #[arg(short = 'a', long)]
    pub artist: Option<String>,
    #[arg(short = 'l', long)]
    pub album: Option<String>,
    #[arg(long)]
    pub artists: Vec<String>,
    #[arg(long)]
    pub tracks: Vec<String>,
    #[arg(long, default_value = "10")]
    pub count: usize,
    #[arg(long)]
    pub repetition: bool,
    #[arg(long)]
    pub preview: bool,
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Args)]
pub struct QueueArgs {
    #[command(subcommand)]
    pub command: QueueCommands,
}

#[derive(Subcommand)]
pub enum QueueCommands {
    Create {
        #[arg(long)]
        file: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        track: Vec<String>,
        #[arg(long)]
        album: Vec<String>,
        #[arg(long)]
        artist: Vec<String>,
    },
    Preview {
        #[arg(long)]
        file: String,
    },
    Run {
        #[arg(long)]
        file: String,
        #[arg(long)]
        shuffle: bool,
        #[arg(long)]
        preview: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Args)]
pub struct LookupArgs {
    #[arg(value_enum)]
    pub kind: LookupKind,
    pub artist: Option<String>,
    pub name: Option<String>,
}

#[derive(Clone, ValueEnum)]
pub enum LookupKind {
    Track,
    Album,
    Artist,
}

impl Cli {
    pub fn common(&self) -> CommonArgsView {
        CommonArgsView {
            dry_run: match &self.command {
                Commands::Track(a) => a.common.dry_run,
                Commands::Album(a) => a.common.dry_run,
                Commands::Artist(a) => a.common.dry_run,
                Commands::Random(a) => a.common.dry_run,
                Commands::Queue(_) => false,
                _ => false,
            },
            yes: match &self.command {
                Commands::Track(a) => a.common.yes,
                Commands::Album(a) => a.common.yes,
                Commands::Artist(a) => a.common.yes,
                Commands::Random(a) => a.common.yes,
                Commands::Queue(_) => false,
                _ => false,
            },
            seed: match &self.command {
                Commands::Track(a) => a.common.seed,
                Commands::Album(a) => a.common.seed,
                Commands::Artist(a) => a.common.seed,
                Commands::Random(a) => a.common.seed,
                _ => None,
            },
            verbose: self.verbose,
            quiet: self.quiet,
            json: self.json,
        }
    }
}

#[derive(Clone, Copy)]
pub struct CommonArgsView {
    pub dry_run: bool,
    pub yes: bool,
    pub seed: Option<u64>,
    pub verbose: bool,
    pub quiet: bool,
    pub json: bool,
}

#[derive(Serialize)]
struct ConfigOutput {
    api_key_configured: bool,
    api_secret_configured: bool,
    session_file: String,
    queue_dir: String,
    cache_dir: String,
}

pub async fn show_config(json: bool) -> Result<()> {
    let config = Config::load()?;
    let value = ConfigOutput {
        api_key_configured: config.api_key.is_some(),
        api_secret_configured: config.api_secret.is_some(),
        session_file: config.session_file.display().to_string(),
        queue_dir: config.queue_dir.display().to_string(),
        cache_dir: config.cache_dir.display().to_string(),
    };
    if json {
        output::print_json(&value)?;
    } else {
        println!("API key configured: {}", value.api_key_configured);
        println!("API secret configured: {}", value.api_secret_configured);
        println!("Session file: {}", value.session_file);
        println!("Queue directory: {}", value.queue_dir);
        println!("Cache directory: {}", value.cache_dir);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_arguments_parse() {
        let cli = Cli::try_parse_from([
            "lfas", "track", "--artist", "Che", "--track", "ON FLEEK", "--count", "2",
        ])
        .expect("track arguments should parse");

        match cli.command {
            Commands::Track(args) => {
                assert_eq!(args.artist.as_deref(), Some("Che"));
                assert_eq!(args.track.as_deref(), Some("ON FLEEK"));
                assert_eq!(args.count, 2);
            }
            _ => panic!("expected track command"),
        }
    }

    #[test]
    fn album_arguments_parse() {
        Cli::try_parse_from(["lfas", "album", "--artist", "Che", "--album", "Album"])
            .expect("album arguments should parse");
    }
}
