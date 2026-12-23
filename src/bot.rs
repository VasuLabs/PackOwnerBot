use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use ferogram::update::Update;
use ferogram::Client;
use tokio::task::{JoinError, JoinSet};
use tokio::time::timeout;

use crate::config::Config;
use crate::handle::handle;
use crate::shutdown;

const MAX_IN_FLIGHT: usize = 64;
const DRAIN_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn run(config: Config) -> Result<()> {
    let (client, shutdown_token) = Client::builder()
        .api_id(config.api_id)
        .api_hash(config.api_hash)
        .session(&config.session_path)
        .connect()
        .await
        .context("failed to connect to Telegram")?;

    if !client
        .is_authorized()
        .await
        .context("failed to check authorization")?
    {
        client
            .bot_sign_in(&config.bot_token)
            .await
            .context("bot sign in failed")?;
        client
            .save_session()
            .await
            .context("failed to save the session")?;
    }

    let me = client
        .get_me()
        .await
        .context("failed to fetch the bot account")?;
    let username: Option<Arc<str>> = me.username.map(Arc::from);
    tracing::info!(username = username.as_deref(), "bot is running");

    let served = serve(&client, username).await;

    if let Err(error) = client.save_session().await {
        tracing::warn!(%error, "failed to save the session on exit");
    }
    shutdown_token.cancel();
    served
}

async fn serve(client: &Client, username: Option<Arc<str>>) -> Result<()> {
    let mut updates = client.stream_updates();
    let mut tasks = JoinSet::new();
    let mut stop = pin!(shutdown::requested());

    loop {
        tokio::select! {
            () = &mut stop => break,
            Some(finished) = tasks.join_next() => report_panic(finished),
            update = updates.next(), if tasks.len() < MAX_IN_FLIGHT => match update {
                Some(Update::NewMessage(message)) if !message.outgoing() => {
                    tasks.spawn(handle(client.clone(), message, username.clone()));
                }
                Some(_) => {}
                None => bail!("the update stream closed unexpectedly"),
            },
        }
    }

    tracing::info!("shutting down");
    let drain = async {
        while let Some(finished) = tasks.join_next().await {
            report_panic(finished);
        }
    };
    if timeout(DRAIN_TIMEOUT, drain).await.is_err() {
        tracing::warn!("some replies did not finish in time");
    }
    Ok(())
}

fn report_panic(finished: Result<(), JoinError>) {
    if let Err(error) = finished {
        tracing::error!(%error, "message handler failed");
    }
}
