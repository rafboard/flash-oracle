# Technical Task: Real Embeddings & Data Linking

**Status:** Pending Implementation
**Target Modules:** `src/storage/`, `src/core/`, `src/brain/`
**Goal:** Replace dummy zero-vectors with real semantic embeddings and fix foreign key linking in signals.

## 1. Problem Definition
1.  **Dummy Embeddings:** `PostgresStore` currently inserts `[0.0, 0.0, ...]` into the `embeddings` table. This renders RAG (Retrieval Augmented Generation) useless, as all distances are zero or random.
2.  **Broken Link:** The `save_signal` method in `StructuredStore` trait only accepts `serde_json::Value`, causing the `related_stimulus_id` column in the database to be filled with `NIL` (zeros) instead of the actual Stimulus UUID.

## 2. Implementation Strategy

### 2.1 Embedding Provider Service
We need a dedicated service to convert text into vectors.

*   **Provider:** Google Gemini Embeddings (matching existing LLM stack).
*   **Model:** `models/gemini-embedding-001` (3072 dimensions).
*   **Location:** `src/brain/embeddings.rs`.

**New Struct:**
```rust
pub struct EmbeddingClient {
    http_client: reqwest::Client,
    api_key: String,
}

impl EmbeddingClient {
    pub async fn embed(&self, text: &str) -> Result<Vec<f32>>;
}
```

### 2.2 Refactoring Storage Traits
The traits in `src/storage/mod.rs` need to be updated to support the full data lifecycle.

**Updated `StructuredStore`:**
```rust
#[async_trait]
pub trait StructuredStore {
    // CHANGE: Now accepts stimulus_id explicitly
    async fn save_signal(&self, stimulus_id: Uuid, data: &serde_json::Value) -> Result<()>;
}
```

**Updated `VectorStore`:**
```rust
#[async_trait]
pub trait VectorStore {
    // CHANGE: Needs to perform embedding internally or accept a vector?
    // Better Architecture: Store performs the embedding (via injected provider) 
    // OR Engine performs embedding and passes generic vector.
    // Decision: Engine orchestrates. Store is dumb.
    
    async fn search(&self, query_embedding: &[f32]) -> Result<String>;
    async fn save_embedding(&self, stimulus_id: Uuid, content: &str, vector: &[f32]) -> Result<()>;
}
```

### 2.3 Wiring it up (`CognitiveEngine`)

The `CognitiveEngine` will now own the `EmbeddingClient`.

**New Process Flow:**
1.  **Ingest:** Receive `Stimulus`.
2.  **Embed (Search):** `EmbeddingClient.embed(stimulus.content)` -> `query_vec`.
3.  **Search:** `VectorStore.search(query_vec)`.
4.  **Reason:** LLM analyzes...
5.  **Save:** 
    *   `StructuredStore.save_signal(stimulus.id, analysis)`.
    *   `EmbeddingClient.embed(stimulus.content)` -> `save_vec` (Reuse if possible).
    *   `VectorStore.save_embedding(stimulus.id, stimulus.content, save_vec)`.

## 3. Required Code Changes

### A. `src/brain/embeddings.rs` (New File)
Implement `EmbeddingClient` calling:
`https://generativelanguage.googleapis.com/v1beta/models/text-embedding-004:embedContent`

### B. `src/storage/mod.rs` & `postgres.rs`
*   Update `StructuredStore::save_signal` signature.
*   Update `VectorStore` methods to take `Vec<f32>` instead of doing magic inside.
*   Update SQL queries in `postgres.rs` to use the passed UUIDs and Vectors.

### C. `src/brain/engine.rs`
*   Add `embedding_client` field.
*   Update `process` logic to call embedder before search/save.
