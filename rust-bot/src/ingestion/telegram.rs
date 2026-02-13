use crate::core::{SourceType, Stimulus};
use crate::ingestion::normalizer::StimulusNormalizer;
use anyhow::{Context, Result};
use async_trait::async_trait;
use grammers_client::Client;
// SqliteSession is re-exported in storages
use grammers_mtsender::SenderPool;
use grammers_session::storages::SqliteSession;
// Update enum is in update module
use grammers_client::update::Update;
use std::io::{self, BufRead, Write};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc::Sender;
use tokio::time::sleep;

pub struct TelegramIngestor {
    api_id: i32,
    api_hash: String,
    target_channels: Vec<String>,
}

impl TelegramIngestor {
    pub fn new(api_id: i32, api_hash: String, target_channels: Vec<String>) -> Self {
        Self {
            api_id,
            api_hash,
            target_channels,
        }
    }

    async fn prompt(message: &str) -> Result<String> {
        let stdout = io::stdout();
        let mut stdout = stdout.lock();
        stdout.write_all(message.as_bytes())?;
        stdout.flush()?;

        let stdin = io::stdin();
        let mut stdin = stdin.lock();
        let mut line = String::new();
        stdin.read_line(&mut line)?;
        Ok(line.trim().to_string())
    }

    async fn run_internal(&self, tx: Sender<Stimulus>) -> Result<()> {
        tracing::info!("Connecting to Telegram via MTProto (Git Version)...");

        // 1. Create Session (Sqlite)
        // SqliteSession::open returns Result<SqliteSession, ...>
        let session = SqliteSession::open("telegram.db")
            .await
            .context("Failed to open telegram.db session configuration")?;
        let session = Arc::new(session);

        // 2. Create SenderPool
        let sender_pool = SenderPool::new(session, self.api_id);

        // Extract updates receiver
        let updates_rx = sender_pool.updates;
        let handle = sender_pool.handle;
        let runner = sender_pool.runner;

        // 3. Spawn Runner in background
        tokio::spawn(runner.run());

        // 4. Create Client
        let client = Client::new(handle);

        // Authentication logic
        if !client.is_authorized().await? {
            tracing::warn!("Telegram: Not authorized. Interactive login required.");
            let phone = Self::prompt("Enter your phone number (international format): ").await?;
            let token = client.request_login_code(&phone, &self.api_hash).await?;
            let code = Self::prompt("Enter the code you received: ").await?;
            client.sign_in(&token, &code).await?;
            tracing::info!("Telegram: Successfully signed in!");
        } else {
            tracing::info!("Telegram: Session loaded. Already authorized.");
        }

        tracing::info!("Telegram Ingestor Listening... 👂");

        // Fetch self for logging
        if let Ok(user) = client.get_me().await {
            tracing::info!(
                "Logged in as: {} (ID: {})",
                user.first_name().unwrap_or("Unknown"),
                user.id().bare_id()
            );
        } else {
            tracing::warn!("Failed to fetch 'me' details (non-fatal).");
        }

        // Resolve target channels to IDs (Robust Resolution)
        let mut target_ids: Vec<i64> = Vec::new();
        let pending_channels: Vec<String> = self.target_channels.clone();

        let mut remaining_channels = Vec::new();
        for channel_name in &pending_channels {
            match client.resolve_username(channel_name).await {
                Ok(Some(peer)) => {
                    let id = peer.id().bare_id();
                    tracing::info!("Resolved channel {} to ID {}", channel_name, id);

                    // Auto-Join: Ensure we are a member of this channel
                    tracing::info!("Checking membership for {}", channel_name);
                    if let Some(peer_ref) = peer.to_ref().await {
                        match client.join_chat(peer_ref).await {
                            Ok(_) => tracing::info!(
                                "Successfully joined (or already in) {}",
                                channel_name
                            ),
                            Err(e) => tracing::warn!("Failed to join {}: {}", channel_name, e),
                        }
                    } else {
                        tracing::warn!(
                            "Could not get peer reference for {} (cannot join)",
                            channel_name
                        );
                    }

                    target_ids.push(id);

                    // Rate limiting: Add delay to avoid triggering Telegram's anti-spam
                    // Random delay between 2-5 seconds to mimic human behavior
                    let delay_secs = 2 + (rand::random::<u64>() % 4);
                    tracing::info!(
                        "Waiting {} seconds before next channel operation...",
                        delay_secs
                    );
                    tokio::time::sleep(tokio::time::Duration::from_secs(delay_secs)).await;
                }
                Ok(None) => {
                    tracing::warn!(
                        "Could not resolve channel (not found?): {}. Will retry later.",
                        channel_name
                    );
                    remaining_channels.push(channel_name.clone());
                }
                Err(e) => {
                    tracing::error!(
                        "Error resolving channel {}: {}. Will retry later.",
                        channel_name,
                        e
                    );
                    remaining_channels.push(channel_name.clone());
                }
            }
        }
        // pending_channels = remaining_channels; // Unused for now

        // Log final list of watched channels
        tracing::info!("---------------------------------------------------");
        tracing::info!("✅ Ingestor is watching {} channels:", target_ids.len());
        for (_name, _id) in self.target_channels.iter().zip(target_ids.iter()) {
            // Note: This zip assumes strict ordering which is true since we push in order
            // But if resolution failed for some, target_ids is smaller.
            // Better to store pairs in the loop.
        }
        // Actually, let's fix the loop logic slightly to keep track of names -> ids map for logging
        // We can just log inside the previous loop (which we do).
        // Let's just print the FINAL captured ID list.
        tracing::info!("Active Chat IDs: {:?}", target_ids);
        tracing::info!("---------------------------------------------------");

        // 5. Stream Updates
        let mut stream = client.stream_updates(updates_rx, Default::default()).await;

        loop {
            match stream.next().await {
                Ok(update) => {
                    match update {
                        Update::NewMessage(message) => {
                            let chat_id = message.peer_id().bare_id();
                            let text = message.text();

                            if target_ids.contains(&chat_id) {
                                if !text.is_empty() {
                                    tracing::info!(
                                        "⚡️ MATCH: Event from Watched Channel {} ({}): {}",
                                        chat_id,
                                        chat_id,
                                        text
                                    );

                                    // Forward to Saved Messages (Me)
                                    // Use InputPeer::PeerSelf to send to "Saved Messages"
                                    let forward_text = format!("📢 From {}:\n\n{}", chat_id, text);
                                    match client
                                        .send_message(
                                            grammers_tl_types::enums::InputPeer::PeerSelf,
                                            forward_text,
                                        )
                                        .await
                                    {
                                        Ok(_) => tracing::info!("Forwarded to Saved Messages"),
                                        Err(e) => {
                                            tracing::error!("Failed to forward message: {}", e)
                                        }
                                    }

                                    // Use Normalizer to create Stimulus
                                    // Author ID is chat_id for channel messages usually, or we can look up sender?
                                    // For channels, the author is the channel.
                                    match StimulusNormalizer::normalize(
                                        text,
                                        SourceType::Telegram,
                                        chat_id.to_string(),
                                        vec![], // No media url support yet in basic impl
                                    ) {
                                        Ok(stimulus) => {
                                            if let Err(e) = tx.send(stimulus).await {
                                                tracing::error!(
                                                    "Failed to forward stimulus: {}",
                                                    e
                                                );
                                                return Err(anyhow::anyhow!(
                                                    "Channel closed: {}",
                                                    e
                                                ));
                                            }
                                        }
                                        Err(e) => {
                                            tracing::error!("Failed to normalize stimulus: {}", e);
                                        }
                                    }
                                }
                            } else {
                                // Log ignored messages from untracked chats (Restored by user request)
                                tracing::info!("⚠️ Ignored message from untracked Chat ID: {}. (Not in target_ids)", chat_id);
                            }
                        }
                        _ => {}
                    }
                }
                Err(e) => {
                    tracing::error!("Telegram stream disconnected: {}", e);
                    return Err(anyhow::anyhow!("Telegram stream disconnected: {}", e));
                }
            }
        }
    }
}

#[async_trait]
impl super::Ingestor for TelegramIngestor {
    async fn run(&self, tx: Sender<Stimulus>) -> Result<()> {
        let mut backoff = Duration::from_secs(5);
        let max_backoff = Duration::from_secs(60);

        loop {
            tracing::info!("Starting Telegram Ingestor supervisor loop...");

            let tx_clone = tx.clone();
            match self.run_internal(tx_clone).await {
                Ok(_) => {
                    tracing::warn!(
                        "Telegram Ingestor finished unexpectedly (clean exit). Restarting..."
                    );
                }
                Err(e) => {
                    tracing::error!(
                        "Telegram Ingestor crashed: {}. Restarting in {:?}...",
                        e,
                        backoff
                    );
                }
            }

            sleep(backoff).await;
            backoff = std::cmp::min(backoff * 2, max_backoff);
            if backoff == max_backoff {
                tracing::warn!(
                    "Telegram Ingestor is unstable. Reconnection interval capped at 60s."
                );
            }
        }
    }
}
