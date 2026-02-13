use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait VectorStore {
    /// Search for similar content using a pre-computed vector.
    async fn search(&self, query_embedding: &[f32]) -> Result<String>;

    /// Save a new embedding linked to a stimulus.
    async fn save_embedding(&self, stimulus_id: Uuid, content: &str, vector: &[f32]) -> Result<()>;
}

// Mock implementation for testing
pub struct MockVectorStore;

#[async_trait]
impl VectorStore for MockVectorStore {
    async fn search(&self, _query_embedding: &[f32]) -> Result<String> {
        Ok("Mock context".to_string())
    }

    async fn save_embedding(
        &self,
        _stimulus_id: Uuid,
        _content: &str,
        _vector: &[f32],
    ) -> Result<()> {
        Ok(())
    }
}
