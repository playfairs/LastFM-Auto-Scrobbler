use rand::{SeedableRng, rngs::StdRng, seq::SliceRandom};
use serde::Serialize;

use crate::error::{AppError, Result};

const TIMESTAMP_WINDOW_SECONDS: i64 = 7 * 24 * 60 * 60;
const MINIMUM_AGE_SECONDS: i64 = 3 * 60;

#[derive(Clone, Debug, Serialize)]
pub struct Scrobble {
    pub artist: String,
    pub track: String,
    pub album: Option<String>,
    pub timestamp: i64,
}

pub fn timestamps(count: usize, now: i64, seed: Option<u64>) -> Result<Vec<i64>> {
    let earliest = now - TIMESTAMP_WINDOW_SECONDS;
    let latest = now - MINIMUM_AGE_SECONDS;
    let available = (latest - earliest + 1) as usize;
    if count > available {
        return Err(AppError::message(format!(
            "Cannot assign {count} unique timestamps within the seven-day window"
        )));
    }

    let mut offsets = match seed {
        Some(seed) => {
            rand::seq::index::sample(&mut StdRng::seed_from_u64(seed), available, count).into_vec()
        }
        None => rand::seq::index::sample(&mut rand::thread_rng(), available, count).into_vec(),
    };
    offsets.sort_unstable();
    Ok(offsets
        .into_iter()
        .map(|offset| earliest + offset as i64)
        .collect())
}

pub fn assign_timestamps(scrobbles: &mut [Scrobble], seed: Option<u64>) -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    let timestamps = timestamps(scrobbles.len(), now, seed)?;
    for (scrobble, timestamp) in scrobbles.iter_mut().zip(timestamps) {
        scrobble.timestamp = timestamp;
    }
    Ok(())
}

pub fn shuffle<T>(items: &mut [T], seed: Option<u64>) {
    match seed {
        Some(seed) => items.shuffle(&mut StdRng::seed_from_u64(seed)),
        None => items.shuffle(&mut rand::thread_rng()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_are_unique_chronological_and_within_requested_window() {
        let now = 1_000_000;
        let timestamps = timestamps(500, now, Some(7)).unwrap();

        assert_eq!(timestamps.len(), 500);
        assert!(timestamps.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(
            timestamps
                .iter()
                .all(|timestamp| *timestamp >= now - TIMESTAMP_WINDOW_SECONDS
                    && *timestamp <= now - MINIMUM_AGE_SECONDS)
        );
    }

    #[test]
    fn timestamp_generation_is_reproducible_with_a_seed() {
        assert_eq!(
            timestamps(10, 1_000_000, Some(7)).unwrap(),
            timestamps(10, 1_000_000, Some(7)).unwrap()
        );
    }

    #[test]
    fn zero_scrobbles_produces_no_timestamps() {
        assert!(timestamps(0, 1000, None).unwrap().is_empty());
    }
}
