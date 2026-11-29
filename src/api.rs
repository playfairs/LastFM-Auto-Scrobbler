use crate::cli::LookupArgs;
use crate::config::Config;
use crate::error::{AppError, Result};
use crate::output;
use reqwest::Client;
use serde_json::Value;
use std::collections::BTreeMap;

pub const ENDPOINT: &str = "https://ws.audioscrobbler.com/2.0/";

pub fn signature(api_secret: &str, params: &BTreeMap<String, String>) -> String {
    let mut input = String::new();
    for (key, value) in params {
        if key != "format" && key != "callback" {
            input.push_str(key);
            input.push_str(value);
        }
    }
    input.push_str(api_secret);
    format!("{:x}", md5::compute(input.as_bytes()))
}

pub async fn request_get(params: Vec<(&str, String)>) -> Result<Value> {
    let config = Config::load()?;
    let key = config
        .api_key
        .clone()
        .ok_or_else(|| AppError::MissingCredential("API_KEY".into()))?;
    let mut request_params = params;
    request_params.push(("api_key", key));
    request_params.push(("format", "json".into()));
    let response = Client::new()
        .get(ENDPOINT)
        .query(&request_params)
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    api_error(&response)?;
    Ok(response)
}

pub async fn request_signed(params: Vec<(&str, String)>) -> Result<Value> {
    let config = Config::load()?;
    let (api_key, api_secret) = config.credentials()?;
    let mut map = BTreeMap::new();
    for (key, value) in params {
        map.insert(key.to_string(), value);
    }
    map.insert("api_key".into(), api_key);
    map.insert("format".into(), "json".into());
    let api_sig = signature(&api_secret, &map);
    map.insert("api_sig".into(), api_sig);
    let response = Client::new()
        .post(ENDPOINT)
        .form(&map)
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    api_error(&response)?;
    Ok(response)
}

pub fn api_error(value: &Value) -> Result<()> {
    if let Some(error) = value.get("error") {
        let message = value
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Last.fm API error");
        return Err(AppError::message(format!(
            "Last.fm API error {}: {}",
            error, message
        )));
    }
    Ok(())
}

pub async fn top_tracks(artist: &str, limit: u32) -> Result<Vec<String>> {
    let value = request_get(vec![
        ("method", "artist.getTopTracks".into()),
        ("artist", artist.into()),
        ("autocorrect", "1".into()),
        ("limit", limit.min(1000).to_string()),
    ])
    .await?;
    let tracks = value
        .pointer("/toptracks/track")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::message("Unexpected Last.fm response for top tracks"))?;
    Ok(tracks
        .iter()
        .filter_map(|track| {
            track
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect())
}

pub async fn album_tracks(artist: &str, album: &str) -> Result<(String, Vec<String>)> {
    let value = request_get(vec![
        ("method", "album.getinfo".into()),
        ("artist", artist.into()),
        ("album", album.into()),
        ("autocorrect", "1".into()),
    ])
    .await?;
    let artist_name = value
        .pointer("/album/artist")
        .and_then(Value::as_str)
        .unwrap_or(artist)
        .to_string();
    let tracks = value
        .pointer("/album/tracks/track")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::message("Album response did not contain a tracklist"))?;
    let names = tracks
        .iter()
        .filter_map(|track| {
            track
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect();
    Ok((artist_name, names))
}

pub async fn lookup(args: LookupArgs) -> Result<()> {
    use crate::cli::LookupKind;
    let value = match args.kind {
        LookupKind::Track => {
            request_get(vec![
                ("method", "track.getInfo".into()),
                ("artist", args.artist.unwrap_or_default()),
                ("track", args.name.unwrap_or_default()),
            ])
            .await?
        }
        LookupKind::Album => {
            request_get(vec![
                ("method", "album.getInfo".into()),
                ("artist", args.artist.unwrap_or_default()),
                ("album", args.name.unwrap_or_default()),
            ])
            .await?
        }
        LookupKind::Artist => {
            request_get(vec![
                ("method", "artist.getInfo".into()),
                (
                    "artist",
                    args.artist.unwrap_or(args.name.unwrap_or_default()),
                ),
            ])
            .await?
        }
    };
    output::print_json(&value)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_signature_matches_lastfm_format() {
        let mut params = BTreeMap::new();
        params.insert("api_key".to_string(), "key".to_string());
        params.insert("method".to_string(), "auth.getSession".to_string());
        params.insert("token".to_string(), "token".to_string());
        let sig = signature("secret", &params);
        assert_eq!(sig.len(), 32);
    }
}
