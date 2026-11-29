use crate::api;
use crate::cli::{AlbumArgs, ArtistArgs, CommonArgsView, RandomArgs, TrackArgs};
use crate::error::{AppError, Result};
use crate::output;
use crate::plan::{self, Scrobble};
use crate::session;
use dialoguer::Confirm;
use rand::seq::SliceRandom;
use rand::SeedableRng;
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

#[derive(Serialize)]
struct ExecutionSummary {
    planned: usize,
    succeeded: usize,
    failed: usize,
}

pub async fn track(args: TrackArgs, common: CommonArgsView) -> Result<()> {
    let artist = prompt_optional(args.artist, "Artist")?;
    let track = prompt_optional(args.track, "Track")?;
    let album = args.album;
    let mut entries = Vec::new();
    for _ in 0..args.count {
        entries.push((artist.clone(), track.clone(), album.clone()));
    }
    let plan = build_entries(
        entries,
        common.seed,
        &args.common.timestamp,
        args.common.delay,
        args.common.start_timestamp,
    );
    execute(plan, common).await
}

pub async fn album(args: AlbumArgs, common: CommonArgsView) -> Result<()> {
    let artist = prompt_optional(args.artist, "Artist")?;
    let album = prompt_optional(args.album, "Album")?;
    let (artist_name, mut tracks) = api::album_tracks(&artist, &album).await?;
    if !args.tracks.is_empty() {
        tracks = args
            .tracks
            .into_iter()
            .filter_map(|index| tracks.get(index.saturating_sub(1) as usize).cloned())
            .collect();
    }
    if args.shuffle {
        plan::shuffle(&mut tracks, common.seed);
    }
    let mut entries = Vec::new();
    for _ in 0..args.repetitions {
        entries.extend(
            tracks
                .iter()
                .cloned()
                .map(|track| (artist_name.clone(), track, Some(album.clone()))),
        );
    }
    execute(
        build_entries(
            entries,
            common.seed,
            &args.common.timestamp,
            args.common.delay,
            args.common.start_timestamp,
        ),
        common,
    )
    .await
}

pub async fn artist(args: ArtistArgs, common: CommonArgsView) -> Result<()> {
    let artist = prompt_optional(args.artist, "Artist")?;
    let mut tracks = api::top_tracks(&artist, args.limit).await?;
    if args.unique {
        tracks.sort();
        tracks.dedup();
    }
    if args.shuffle {
        plan::shuffle(&mut tracks, common.seed);
    }
    if tracks.is_empty() {
        return Err(AppError::message("No tracks were returned for this artist"));
    }
    let mut selected = Vec::new();
    if let Some(track) = args.track {
        selected.push(track);
    } else if args.count >= tracks.len() {
        selected.extend(tracks);
    } else {
        match args.common.seed {
            Some(seed) => {
                let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
                tracks.shuffle(&mut rng);
            }
            None => tracks.shuffle(&mut rand::thread_rng()),
        }
        selected.extend(tracks.into_iter().take(args.count));
    }
    let entries = selected
        .into_iter()
        .map(|track| (artist.clone(), track, None))
        .collect();
    execute(
        build_entries(
            entries,
            common.seed,
            &args.common.timestamp,
            args.common.delay,
            args.common.start_timestamp,
        ),
        common,
    )
    .await
}

pub async fn random(args: RandomArgs, common: CommonArgsView) -> Result<()> {
    let mut entries: Vec<(String, String, Option<String>)> = Vec::new();
    for artist in &args.artists {
        entries.extend(
            api::top_tracks(artist, 50)
                .await?
                .into_iter()
                .map(|track| (artist.clone(), track, None)),
        );
    }
    if let Some(artist) = &args.artist {
        if let Some(album) = &args.album {
            let (artist_name, tracks) = api::album_tracks(artist, album).await?;
            entries.extend(
                tracks
                    .into_iter()
                    .map(|track| (artist_name.clone(), track, Some(album.clone()))),
            );
        } else {
            entries.extend(
                api::top_tracks(artist, 50)
                    .await?
                    .into_iter()
                    .map(|track| (artist.clone(), track, None)),
            );
        }
    }
    entries.extend(args.tracks.iter().filter_map(|spec| {
        spec.split_once(" - ")
            .map(|(artist, track)| (artist.to_string(), track.to_string(), None))
    }));
    if entries.is_empty() {
        return Err(AppError::message(
            "Random mode requires an artist, album, or track list",
        ));
    }
    match args.common.seed {
        Some(seed) => entries.shuffle(&mut rand::rngs::StdRng::seed_from_u64(seed)),
        None => entries.shuffle(&mut rand::thread_rng()),
    }
    let mut selected = Vec::new();
    for i in 0..args.count {
        if args.repetition {
            selected.push(entries[i % entries.len()].clone());
        } else if i < entries.len() {
            selected.push(entries[i].clone());
        }
    }
    execute(
        build_entries(
            selected,
            common.seed,
            &args.common.timestamp,
            args.common.delay,
            args.common.start_timestamp,
        ),
        common,
    )
    .await
}

fn prompt_optional(value: Option<String>, label: &str) -> Result<String> {
    match value {
        Some(value) if !value.trim().is_empty() => Ok(value),
        _ => {
            let value = dialoguer::Input::<String>::new()
                .with_prompt(label)
                .interact_text()
                .map_err(|error| AppError::message(error.to_string()))?;
            if value.trim().is_empty() {
                Err(AppError::message(format!("{label} cannot be empty")))
            } else {
                Ok(value)
            }
        }
    }
}

fn build_entries(
    entries: Vec<(String, String, Option<String>)>,
    seed: Option<u64>,
    timestamp: &crate::cli::TimestampMode,
    delay: u64,
    start: Option<i64>,
) -> Vec<Scrobble> {
    let timestamps = plan::timestamps(entries.len(), timestamp, delay, start, seed);
    entries
        .into_iter()
        .zip(timestamps)
        .map(|((artist, track, album), timestamp)| Scrobble {
            artist,
            track,
            album,
            timestamp,
        })
        .collect()
}

pub async fn execute(plan: Vec<Scrobble>, common: CommonArgsView) -> Result<()> {
    preview(&plan, common.json, common.quiet)?;
    if common.dry_run {
        return Ok(());
    }
    if !common.yes
        && !Confirm::new()
            .with_prompt("Submit these scrobbles")
            .default(false)
            .interact()
            .unwrap_or(false)
    {
        println!("Cancelled.");
        return Ok(());
    }
    let key = session::load()?;
    let mut succeeded = 0;
    let mut failed = 0;
    for (index, item) in plan.iter().enumerate() {
        let mut params = vec![
            ("method", "track.scrobble".to_string()),
            ("sk", key.clone()),
            ("artist", item.artist.clone()),
            ("track", item.track.clone()),
            ("timestamp", item.timestamp.to_string()),
        ];
        if let Some(album) = &item.album {
            params.push(("album", album.clone()));
        }
        match submit_with_retry(params).await {
            Ok(_) => {
                succeeded += 1;
                if !common.quiet {
                    println!(
                        "{}/{}: {} - {}",
                        index + 1,
                        plan.len(),
                        item.artist,
                        item.track
                    );
                }
            }
            Err(error) => {
                failed += 1;
                eprintln!("{}/{} failed: {}", index + 1, plan.len(), error);
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let summary = ExecutionSummary {
        planned: plan.len(),
        succeeded,
        failed,
    };
    if common.json {
        output::print_json(&summary)?;
    } else if !common.quiet {
        println!(
            "Summary: {} planned, {} succeeded, {} failed",
            summary.planned, summary.succeeded, summary.failed
        );
    }
    if failed > 0 {
        Err(AppError::message(format!("{} scrobble(s) failed", failed)))
    } else {
        Ok(())
    }
}

async fn submit_with_retry(params: Vec<(&str, String)>) -> Result<Value> {
    for attempt in 0..3 {
        match api::request_signed(params.clone()).await {
            Ok(value) => return Ok(value),
            Err(_error) if attempt < 2 => {
                tokio::time::sleep(Duration::from_millis(500 * (attempt as u64 + 1))).await;
                continue;
            }
            Err(error) => return Err(error),
        }
    }
    unreachable!()
}

fn preview(plan: &[Scrobble], json: bool, quiet: bool) -> Result<()> {
    if json {
        output::print_json(&plan)?;
    } else if !quiet {
        for (index, item) in plan.iter().enumerate() {
            let album = item
                .album
                .as_deref()
                .map(|value| format!(" [{}]", value))
                .unwrap_or_default();
            println!(
                "{:>4}: {} - {}{} @ {}",
                index + 1,
                item.artist,
                item.track,
                album,
                item.timestamp
            );
        }
    }
    Ok(())
}
