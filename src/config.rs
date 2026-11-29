use crate::error::{AppError, Result};
use std::path::PathBuf;

pub struct Config {
    pub api_key: Option<String>,
    pub api_secret: Option<String>,
    pub session_file: PathBuf,
    pub queue_dir: PathBuf,
    pub cache_dir: PathBuf,
}

impl Config {
    pub fn load() -> Result<Self> {
        let base = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("lfas");
        Ok(Self {
            api_key: std::env::var("API_KEY").ok(),
            api_secret: std::env::var("API_SECRET").ok(),
            session_file: std::env::var_os("LFAS_SESSION_FILE")
                .map(PathBuf::from)
                .unwrap_or_else(|| base.join("session")),
            queue_dir: std::env::var_os("LFAS_QUEUE_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| base.join("queues")),
            cache_dir: std::env::var_os("LFAS_CACHE_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| base.join("cache")),
        })
    }

    pub fn credentials(&self) -> Result<(String, String)> {
        Ok((
            self.api_key
                .clone()
                .ok_or_else(|| AppError::MissingCredential("API_KEY".into()))?,
            self.api_secret
                .clone()
                .ok_or_else(|| AppError::MissingCredential("API_SECRET".into()))?,
        ))
    }
}
