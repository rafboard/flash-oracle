# Brain Technical Specification v3.0
**Project:** Autonomous Intelligence & Monitoring Brain (Rust Edition)
**Author:** Willy (AI Agent)
**Reviewer:** Rafa (Senior Software Eng)
**Date:** 2026-02-03

## 1. Architectural Overview & Module Structure

The Brain is an asynchronous, high-concurrency **Intelligence Processing Unit** written in **Rust**. It follows a strictly modular architecture to ensure separation of concerns between ingestion, reasoning, and storage.

### 1.1 Crate/Module Organization
The codebase will be organized into the following core modules. Each class/struct defined in this spec must reside in its specific module path:

*   **`crate::core`**: Defines shared data types (`Stimulus`, `Signal`) and Errors.
*   **`crate::ingestion`**: Contains the **Normalization Layer**.
    *   Target Implementation: `struct StimulusNormalizer`
    *   Responsibility: Converting raw JSON/Webhooks into `Stimulus` structs.
*   **`crate::memory`**: Contains the **Hot Buffer** logic.
    *   Target Implementation: `struct HotBuffer` (backed by Redis or DashMap).
    *   Responsibility: Deduplication and velocity filtering.
*   **`crate::brain`**: Contains the **Cognitive Engine**.
    *   Target Implementation: `struct CognitiveEngine`
    *   Responsibility: Orchestrating the LLM calls and decision making.
*   **`crate::storage`**: Contains persistence traits and implementations.
    *   `mod vector`: `trait VectorStore` (Qdrant implementation).
    *   `mod sql`: `trait StructuredStore` (PostgreSQL/SQLx implementation).

### 1.2 Data Flow Pipeline
1.  **Ingest:** `ingestion::StimulusNormalizer` receives raw bytes -> outputs `Stimulus`.
2.  **Filter:** `memory::HotBuffer` checks `Stimulus` -> returns `bool` (process or discard).
3.  **Process:** `brain::CognitiveEngine` takes valid `Stimulus` -> queries `storage::vector` -> calls LLM -> returns `Analysis`.
4.  **Persist:** `Analysis` result is split:
    *   Hard facts -> `storage::sql`.
    *   Context embeddings -> `storage::vector`.

---

## 2. Core Struct Definitions (Rust)

### 2.1 Ingestion Module (`src/ingestion/mod.rs`)

```rust
use crate::core::Stimulus;
use anyhow::Result;

/// Responsible for parsing raw payloads from external sources (Telegram, Twitter).
pub struct StimulusNormalizer;

impl StimulusNormalizer {
    /// Normalizes input into a common Stimulus format.
    /// @param raw_payload: The JSON string or bytes from the source.
    /// @param source_type: Enum indicating origin (Telegram, X, RSS).
    pub fn normalize(raw_payload: &str, source_type: SourceType) -> Result<Stimulus> {
        // Implementation:
        // 1. Deserialize generic JSON based on source_type.
        // 2. Map fields to Stimulus struct.
        // 3. Return Stimulus.
        todo!()
    }
}
```

### 2.2 Memory Module (`src/memory/buffer.rs`)

```rust
use crate::core::Stimulus;

/// Short-term volatile memory for deduplication and spam filtering.
/// Should use an async store like Redis or an in-memory DashMap.
pub struct HotBuffer {
    // client: redis::Client or similar
}

impl HotBuffer {
    /// Checks if a stimulus is novel or spam.
    /// Returns true if it should be processed.
    pub async fn check_virality(&self, stimulus: &Stimulus) -> bool {
        // Implementation:
        // 1. Calculate hash/similarity of stimulus.content.
        // 2. Check if seen in last N minutes.
        // 3. Increment counter for velocity check.
        todo!()
    }
}
```

### 2.3 Brain Module (`src/brain/engine.rs`)

```rust
use crate::core::{Stimulus, Analysis};
use crate::storage::{VectorStore, StructuredStore};

/// The central orchestration logic.
pub struct CognitiveEngine<V: VectorStore, S: StructuredStore> {
    vector_store: V,
    structured_store: S,
    llm_client: Box<dyn LlmProvider>, // Trait for Gemini/OpenAI
}

impl<V: VectorStore, S: StructuredStore> CognitiveEngine<V, S> {
    
    pub async fn process(&self, stimulus: Stimulus) -> Result<()> {
        // 1. Recall Phase (RAG)
        let context = self.vector_store.search(&stimulus.content).await?;
        
        // 2. Reasoning Phase
        let analysis = self.llm_client.analyze(
            &stimulus.content, 
            &context, 
            SYSTEM_PROMPT
        ).await?;
        
        // 3. Dual Storage Phase
        if analysis.is_actionable {
            // Save Hard Facts (SQL)
            self.structured_store.save_signal(&analysis.extracted_data).await?;
            
            // Save Embeddings (Vector)
            self.vector_store.save_embedding(&stimulus).await?;
        }
        
        Ok(())
    }
}
```

---

## 3. Data Models (`src/core/models.rs`)

### 3.1 Stimulus (The Input Unit)
```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stimulus {
    pub id: Uuid,
    pub ingested_at: DateTime<Utc>,
    pub source: SourceType, // Enum: Telegram, Twitter, Webhook
    pub author_id: String,
    pub content_text: String,
    pub media_urls: Vec<String>,
}
```

### 3.2 Signal (The Output Unit)
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub id: Uuid,
    pub related_stimulus_id: Uuid,
    pub event_type: EventType, // Enum: Hack, PriceSpike, News
    pub priority: PriorityLevel, // Enum: Low, Medium, High, Critical
    pub payload: serde_json::Value, // Structured extracted data
}
```

---

## 4. Prompt Engineering

### 4.1 System Prompt
*Constant definition location: `src/brain/prompts.rs`*

```text
ROLE:
You are an Elite Intelligence Analyst for Crypto & Tech markets.

OBJECTIVE:
Analyze the incoming stream of information. Separate NOISE from SIGNAL.

INPUT:
A raw message (Tweet, Telegram Post, News Header).

TASK:
1. CLASSIFY: Is this FUD, News, Tech Update, or Spam?
2. EXTRACT: Pull out Entities ($TICKERS), Sentiment (0-1), and Event Type.
3. CONNECT: Does this match the provided CONTEXT?

OUTPUT FORMAT (JSON ONLY):
{
  "is_relevant": true,
  "category": "SECURITY_INCIDENT",
  "entities": ["CURVE", "CRV"],
  "sentiment_score": -0.9,
  "summary": "Critical reentrancy bug found in Curve pools.",
  "action_required": true
}
```

---

## 5. Technology Stack (Rust Ecosystem)

*   **Runtime:** `tokio` (Industry standard for async I/O).
*   **Web Server (Webhooks):** `axum` (Ergonomic, robust).
*   **Database (SQL):** `sqlx` (Async, type-checked SQL queries) connecting to PostgreSQL.
*   **Database (Vector):** `qdrant-client` (Native Rust client for Qdrant) OR `lancedb` (embedded).
*   **LLM Client:** `reqwest` for raw API calls or `async-openai` crate (compatible with generic OpenAI-like endpoints).
*   **Serialization:** `serde` + `serde_json`.
*   **Error Handling:** `anyhow` (App level) + `thiserror` (Lib level).
