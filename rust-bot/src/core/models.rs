use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SourceType {
    Telegram,
    Twitter,
    Webhook,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EventType {
    Hack,
    PriceSpike,
    News,
    TechUpdate,
    Spam,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PriorityLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stimulus {
    pub id: Uuid,
    pub ingested_at: DateTime<Utc>,
    pub source: SourceType, // Enum: Telegram, Twitter, Webhook
    pub author_id: String,
    pub content_text: String,
    pub media_urls: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub id: Uuid,
    pub related_stimulus_id: Uuid,
    pub event_type: EventType,      // Enum: Hack, PriceSpike, News
    pub priority: PriorityLevel,    // Enum: Low, Medium, High, Critical
    pub payload: serde_json::Value, // Structured extracted data
}
