use std::{env, net::SocketAddr, path::PathBuf};

use anyhow::{Context, Result};

/// Runtime settings, read from `VLT_*` environment variables.
#[derive(Debug, Clone)]
pub struct Config {
    /// Where documents and projects live as normal files (the Vault drive).
    pub data_dir: PathBuf,
    /// Where the SQLite database and search index live (the SSD).
    pub state_dir: PathBuf,
    /// Address the web server listens on.
    pub bind: SocketAddr,
    /// Name used in the Home page greeting.
    pub owner_name: String,
    /// Time zone for greetings and timestamps, from `TZ` (default Europe/London).
    pub timezone: chrono_tz::Tz,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let bind = var_or("VLT_BIND", "0.0.0.0:8020");
        Ok(Self {
            data_dir: var_or("VLT_DATA_DIR", "./dev-data/data").into(),
            state_dir: var_or("VLT_STATE_DIR", "./dev-data/state").into(),
            bind: bind
                .parse()
                .with_context(|| format!("VLT_BIND is not a valid address: {bind}"))?,
            owner_name: var_or("VLT_OWNER_NAME", "there"),
            timezone: {
                let tz = var_or("TZ", "Europe/London");
                tz.parse()
                    .map_err(|_| anyhow::anyhow!("TZ is not a known time zone: {tz}"))?
            },
        })
    }

    pub fn database_path(&self) -> PathBuf {
        self.state_dir.join("vlt.db")
    }
}

fn var_or(key: &str, default: &str) -> String {
    env::var(key)
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_owned())
}
