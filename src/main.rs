//! Vlt: a private, self-hosted archive for personal documents and projects.

mod config;
mod db;
mod storage;
mod web;

use anyhow::{Context, Result, bail};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};
use tracing_subscriber::EnvFilter;

use crate::{config::Config, web::AppState};

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::from_env()?;

    // `vlt healthcheck` is used by Docker's HEALTHCHECK, so the image needs no curl.
    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        return healthcheck(&config).await;
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_env("VLT_LOG")
                .unwrap_or_else(|_| EnvFilter::new("vlt=info,tower_http=warn")),
        )
        .init();

    storage::ensure_layout(&config.data_dir, &config.state_dir)?;
    let db = db::connect(&config).await?;

    let listener = TcpListener::bind(config.bind)
        .await
        .with_context(|| format!("could not listen on {}", config.bind))?;
    tracing::info!(
        address = %config.bind,
        data = %config.data_dir.display(),
        state = %config.state_dir.display(),
        "Vlt {} is running",
        env!("CARGO_PKG_VERSION"),
    );

    let app = web::router(AppState {
        db: db.clone(),
        config,
    });
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    db.close().await;
    tracing::info!("stopped");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

async fn healthcheck(config: &Config) -> Result<()> {
    let addr = format!("127.0.0.1:{}", config.bind.port());
    let mut stream = TcpStream::connect(&addr)
        .await
        .context("Vlt is not listening")?;
    stream
        .write_all(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .await?;
    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    if response.starts_with("HTTP/1.1 200") {
        Ok(())
    } else {
        bail!(
            "unhealthy: {}",
            response.lines().next().unwrap_or("no response")
        )
    }
}
