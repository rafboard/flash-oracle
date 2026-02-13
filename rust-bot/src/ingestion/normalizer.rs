use crate::core::{SourceType, Stimulus};
use anyhow::Result;
use chrono::Utc;
use uuid::Uuid;

/// Responsible for parsing raw payloads from external sources (Telegram, Twitter).
pub struct StimulusNormalizer;

impl StimulusNormalizer {
    /// Normalizes input into a common Stimulus format.
    /// @param raw_payload: The JSON string or bytes from the source.
    /// @param source_type: Enum indicating origin (Telegram, X, RSS).
    /// @param author_id: ID of the message author/sender
    /// @param media_urls: List of URLs for any media attachments
    pub fn normalize(
        content_text: &str,
        source_type: SourceType,
        author_id: String,
        media_urls: Vec<String>,
    ) -> Result<Stimulus> {
        // In a real scenario, this might parse complex JSON.
        // For now, since TelegramIngestor already extracts text, we construct directly.

        Ok(Stimulus {
            id: Uuid::new_v4(),
            ingested_at: Utc::now(),
            source: source_type,
            author_id,
            content_text: content_text.to_string(),
            media_urls,
        })
    }
}
