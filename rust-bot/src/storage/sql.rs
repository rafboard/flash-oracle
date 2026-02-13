use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait StructuredStore {
    /// Save a structured signal linked to a source stimulus.
    async fn save_signal(&self, stimulus_id: Uuid, data: &serde_json::Value) -> Result<()>;
}

// Mock implementation for testing
pub struct MockStructuredStore;

#[async_trait]
impl StructuredStore for MockStructuredStore {
    async fn save_signal(&self, _stimulus_id: Uuid, _data: &serde_json::Value) -> Result<()> {
        Ok(())
    }
}
