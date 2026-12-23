mod bot;
mod config;
mod handle;
mod pack;
mod profile;
mod request;
mod shutdown;
mod text;

use anyhow::Result;
use tracing_subscriber::EnvFilter;

use crate::config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();
    let config = Config::from_env()?;
    bot::run(config).await
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("packownerbot=info,ferogram=warn"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}
