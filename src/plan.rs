use chrono::Utc;
use rand::{rngs::StdRng, seq::SliceRandom, SeedableRng};
use serde::Serialize;

use crate::cli::TimestampMode;

#[derive(Clone, Debug, Serialize)]
pub struct Scrobble {
    pub artist: String,
    pub track: String,
    pub album: Option<String>,
    pub timestamp: i64,
}

pub fn timestamps(
    count: usize,
    mode: &TimestampMode,
    spacing: u64,
    start: Option<i64>,
    _seed: Option<u64>,
) -> Vec<i64> {
    let now = Utc::now().timestamp();
    match mode {
        TimestampMode::Fixed => vec![start.unwrap_or(now); count],
        TimestampMode::Current => {
            let first = start.unwrap_or(now);
            (0..count)
                .map(|i| first + (i as i64) * spacing as i64)
                .collect()
        }
        TimestampMode::Backdated => {
            let end = start.unwrap_or(now);
            (0..count)
                .map(|i| end - ((count - i - 1) as i64) * spacing as i64)
                .collect()
        }
    }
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
    use crate::cli::TimestampMode;

    #[test]
    fn backdated_timestamps_are_chronological() {
        let timestamps = timestamps(3, &TimestampMode::Backdated, 60, Some(1000), None);
        assert_eq!(timestamps, vec![880, 940, 1000]);
    }

    #[test]
    fn fixed_timestamp_is_reused() {
        let timestamps = timestamps(3, &TimestampMode::Fixed, 60, Some(1234), None);
        assert_eq!(timestamps, vec![1234, 1234, 1234]);
    }
}
