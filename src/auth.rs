use crate::api::{request_get, request_signed};
use crate::config::Config;
use crate::error::Result;
use crate::session;
use dialoguer::Confirm;
use serde_json::Value;

pub async fn authenticate(verbose: bool) -> Result<()> {
    let config = Config::load()?;
    let (_, _) = config.credentials()?;
    let token_response = request_get(vec![("method", "auth.getToken".into())]).await?;
    let token = token_response
        .get("token")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            crate::error::AppError::message("Last.fm did not return an authorization token")
        })?;
    let (api_key, _) = config.credentials()?;
    let authorization_url =
        format!("https://www.last.fm/api/auth/?api_key={api_key}&token={token}");
    println!("Authorize lfas in your browser:");
    println!("{authorization_url}");
    if open::that(&authorization_url).is_err() && verbose {
        println!("Could not open a browser automatically.");
    }
    if !Confirm::new()
        .with_prompt("Press enter after authorization")
        .default(true)
        .interact()
        .unwrap_or(false)
    {
        return Ok(());
    }
    let session_response = request_signed(vec![
        ("method", "auth.getSession".into()),
        ("token", token.into()),
    ])
    .await?;
    let key = session_response
        .pointer("/session/key")
        .and_then(Value::as_str)
        .ok_or_else(|| crate::error::AppError::message("Last.fm did not return a session key"))?;
    session::save(key)?;
    println!("Authentication succeeded.");
    Ok(())
}
