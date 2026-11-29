use crate::config::Config;
use crate::error::{AppError, Result};
use crate::output;
use serde::Serialize;
use std::fs;

#[derive(Serialize)]
struct Status {
    authenticated: bool,
    session_file: String,
}

pub async fn manage(clear: bool, json: bool) -> Result<()> {
    let config = Config::load()?;
    if clear {
        if config.session_file.exists() {
            fs::remove_file(&config.session_file)?;
        }
        if json {
            output::print_json(&Status {
                authenticated: false,
                session_file: config.session_file.display().to_string(),
            })?;
        } else {
            println!("Session cleared.");
        }
        return Ok(());
    }
    let authenticated = fs::read_to_string(&config.session_file)
        .map(|key| !key.trim().is_empty())
        .unwrap_or(false);
    if json {
        output::print_json(&Status {
            authenticated,
            session_file: config.session_file.display().to_string(),
        })?;
    } else if authenticated {
        println!("Authenticated: {}", config.session_file.display());
    } else {
        return Err(AppError::MissingSession);
    }
    Ok(())
}

pub fn load() -> Result<String> {
    let config = Config::load()?;
    fs::read_to_string(&config.session_file)
        .map(|value| value.trim().to_string())
        .map_err(|_| AppError::MissingSession)
        .and_then(|key| {
            if key.is_empty() {
                Err(AppError::MissingSession)
            } else {
                Ok(key)
            }
        })
}

pub fn save(key: &str) -> Result<()> {
    let config = Config::load()?;
    if let Some(parent) = config.session_file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&config.session_file, key)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&config.session_file, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}
