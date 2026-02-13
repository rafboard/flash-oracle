# Fix: Storage Module Refactor & Cleanup

**Status:** Critical (Code Hygiene & Compilation Fix)
**Target Modules:** `src/storage/mod.rs`, `src/storage/vector.rs`, `src/storage/sql.rs`
**Goal:** Eliminate duplicate Trait definitions and ensure single source of truth for `VectorStore` and `StructuredStore`.

## 1. Clean `src/storage/mod.rs`
Remove the inline trait definitions. It should only export submodules.

**Content:**
```rust
pub mod postgres;
pub mod sql;
pub mod vector;

pub use postgres::*;
pub use sql::*;
pub use vector::*;
```

## 2. Update `src/storage/vector.rs`
Define the `VectorStore` trait here with the **correct new signatures**.

**Content:**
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

// Mock implementation for testing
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

## 3. Update `src/storage/sql.rs`
Define the `StructuredStore` trait here with the **correct new signatures**.

**Content:**
```rust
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
```
