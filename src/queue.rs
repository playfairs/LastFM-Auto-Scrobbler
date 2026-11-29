use crate::cli::{CommonArgsView, QueueArgs, QueueCommands};
use crate::config::Config;
use crate::error::{AppError, Result};
use crate::plan::Scrobble;
use crate::scrobble;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum QueueItem {
    Track {
        artist: String,
        track: String,
        album: Option<String>,
        repetitions: u32,
    },
    Album {
        artist: String,
        album: String,
        repetitions: u32,
    },
    Artist {
        artist: String,
        count: u32,
        repetitions: u32,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QueueFile {
    pub name: String,
    pub items: Vec<QueueItem>,
}

pub async fn manage(args: QueueArgs, common: CommonArgsView) -> Result<()> {
    match args.command {
        QueueCommands::Create {
            file,
            name,
            track,
            album,
            artist,
        } => {
            let mut items = Vec::new();
            for spec in track {
                let parts: Vec<&str> = spec.splitn(2, " - ").collect();
                if parts.len() != 2 {
                    return Err(AppError::message("Track format must be 'Artist - Track'"));
                }
                items.push(QueueItem::Track {
                    artist: parts[0].to_string(),
                    track: parts[1].to_string(),
                    album: None,
                    repetitions: 1,
                });
            }
            for spec in album {
                let parts: Vec<&str> = spec.splitn(2, " - ").collect();
                if parts.len() != 2 {
                    return Err(AppError::message("Album format must be 'Artist - Album'"));
                }
                items.push(QueueItem::Album {
                    artist: parts[0].to_string(),
                    album: parts[1].to_string(),
                    repetitions: 1,
                });
            }
            for artist_name in artist {
                items.push(QueueItem::Artist {
                    artist: artist_name,
                    count: 20,
                    repetitions: 1,
                });
            }
            let queue = QueueFile {
                name: name.unwrap_or_else(|| "custom".to_string()),
                items,
            };
            let path = resolve_path(&file)?;
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, serde_json::to_string_pretty(&queue)?)?;
            println!("Saved queue: {}", path.display());
            Ok(())
        }
        QueueCommands::Preview { file } => {
            let queue = load(&file)?;
            let plan = build_queue_plan(queue).await?;
            for (index, item) in plan.iter().enumerate() {
                println!(
                    "{:>4}: {} - {}{}",
                    index + 1,
                    item.artist,
                    item.track,
                    item.album
                        .as_deref()
                        .map(|a| format!(" [{a}]"))
                        .unwrap_or_default()
                );
            }
            Ok(())
        }
        QueueCommands::Run {
            file,
            shuffle,
            preview,
            dry_run,
            yes,
        } => {
            let queue = load(&file)?;
            let mut plan = build_queue_plan(queue).await?;
            if shuffle {
                crate::plan::shuffle(&mut plan, None);
            }
            let run_common = CommonArgsView {
                dry_run: dry_run || common.dry_run,
                yes: yes || common.yes,
                verbose: common.verbose,
                quiet: common.quiet,
                json: common.json,
                seed: common.seed,
            };
            if preview {
                for item in &plan {
                    println!(
                        "{} - {}{}",
                        item.artist,
                        item.track,
                        item.album
                            .as_deref()
                            .map(|a| format!(" [{a}]"))
                            .unwrap_or_default()
                    );
                }
            }
            scrobble::execute(plan, run_common).await
        }
    }
}

fn resolve_path(file: &str) -> Result<PathBuf> {
    let path = PathBuf::from(file);
    if path.is_absolute() {
        Ok(path)
    } else {
        Ok(Config::load()?.queue_dir.join(path))
    }
}

fn load(file: &str) -> Result<QueueFile> {
    let path = resolve_path(file)?;
    let text = fs::read_to_string(&path)
        .map_err(|_| AppError::message(format!("Could not read queue file: {}", path.display())))?;
    Ok(serde_json::from_str(&text)?)
}

async fn build_queue_plan(queue: QueueFile) -> Result<Vec<Scrobble>> {
    let mut plan = Vec::new();
    for item in queue.items {
        match item {
            QueueItem::Track {
                artist,
                track,
                album,
                repetitions,
            } => {
                for _ in 0..repetitions {
                    plan.push(Scrobble {
                        artist: artist.clone(),
                        track: track.clone(),
                        album: album.clone(),
                        timestamp: chrono::Utc::now().timestamp(),
                    });
                }
            }
            QueueItem::Album {
                artist,
                album,
                repetitions,
            } => {
                let (artist_name, tracks) = crate::api::album_tracks(&artist, &album).await?;
                for _ in 0..repetitions {
                    for track in &tracks {
                        plan.push(Scrobble {
                            artist: artist_name.clone(),
                            track: track.clone(),
                            album: Some(album.clone()),
                            timestamp: chrono::Utc::now().timestamp(),
                        });
                    }
                }
            }
            QueueItem::Artist {
                artist,
                count,
                repetitions,
            } => {
                let tracks = crate::api::top_tracks(&artist, count).await?;
                for _ in 0..repetitions {
                    for track in &tracks {
                        plan.push(Scrobble {
                            artist: artist.clone(),
                            track: track.clone(),
                            album: None,
                            timestamp: chrono::Utc::now().timestamp(),
                        });
                    }
                }
            }
        }
    }
    Ok(plan)
}
