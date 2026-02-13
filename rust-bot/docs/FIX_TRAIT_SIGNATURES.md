# Fix: Update Storage Trait Signatures

**Status:** Critical (Compilation Blocker)
**Target Modules:** `src/storage/vector.rs`, `src/storage/sql.rs`
**Goal:** Align trait definitions with the new `PostgresStore` implementation and `CognitiveEngine` usage.

## 1. `src/storage/vector.rs`

Replace the entire file content with:

```rust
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

// Mock implementation updated to match trait (for testing without DB)
pub struct MockVectorStore;

#[async_trait]
impl VectorStore for MockVectorStore {
    async fn search(&self, _query_embedding: &[f32]) -> Result<String> {
        Ok("Mock context".to_string())
    }

    async fn save_embedding(&self, _stimulus_id: Uuid, _content: &str, _vector: &[f32]) -> Result<()> {
        Ok(())
    }
}
```

## 2. `src/storage/sql.rs`

Replace the entire file content with:

```rust
use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait StructuredStore {
    /// Save a structured signal linked to a source stimulus.
    async fn save_signal(&self, stimulus_id: Uuid, data: &serde_json::Value) -> Result<()>;
}

// Mock implementation updated to match trait
pub struct MockStructuredStore;

#[async_trait]
impl StructuredStore for MockStructuredStore {
    async fn save_signal(&self, _stimulus_id: Uuid, _data: &serde_json::Value) -> Result<()> {
        Ok(())
    }
}
```
