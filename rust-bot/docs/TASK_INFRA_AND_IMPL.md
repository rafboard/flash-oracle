# Technical Task: Infrastructure & Real Implementation

**Status:** Pending Implementation
**Target Modules:** `src/storage/`, `src/brain/`, `docker/`
**Goal:** Replace temporary Mocks with real PostgreSQL (pgvector) and LLM client implementations.

## 1. Environment Configuration (`.env`)
The application must load sensitive configuration from a `.env` file at runtime.

**Required Variables:**
```ini
# Database (PostgreSQL + pgvector)
DATABASE_URL=postgres://user:password@localhost:5432/flash_oracle

# LLM Provider (Google Gemini or OpenAI)
LLM_API_KEY=AIzaSy...
LLM_MODEL=gemini-1.5-pro-latest

# App Settings
RUST_LOG=info
```

## 2. Infrastructure (Docker)
We need a `docker-compose.yml` (and optional `Dockerfile` if custom build needed) to spin up the database.

**Requirements:**
*   **Image:** `postgres:16` (or newer).
*   **Extensions:** Must enable `vector` (pgvector) extension on initialization.
*   **Persistence:** Mount a volume for data persistence.
*   **Ports:** Expose `5432`.

### 2.1 Database Schema (Migrations)
Create a `migrations/` folder for `sqlx`.
1.  **Enable Extension:** `CREATE EXTENSION IF NOT EXISTS vector;`
2.  **Signals Table:** `CREATE TABLE signals (id UUID PRIMARY KEY, payload JSONB...);`
3.  **Vectors Table:** `CREATE TABLE embeddings (id UUID, vector VECTOR(768), content TEXT...);`

## 3. Storage Implementation (`src/storage/sql.rs`)

Replace `MockStructuredStore` and `MockVectorStore` (or consolidate them). Since we chose PostgreSQL for *both*:

**Struct:**
```rust
pub struct PostgresStore {
    pool: sqlx::PgPool,
}
```

**Implementation Steps:**
1.  **`StructuredStore` Trait:** Implement `save_signal` using `sqlx::query!` to insert into the `signals` table (JSONB column).
2.  **`VectorStore` Trait:** Implement `save_embedding` and `search`.
    *   *Search Logic:* `SELECT content FROM embeddings ORDER BY vector <-> $1 LIMIT 5;` (L2 distance).

## 4. LLM Implementation (`src/brain/engine.rs`)

Replace the hardcoded mock analysis in `CognitiveEngine`.

**Implementation Steps:**
1.  **Client:** Instantiate a HTTP client (`reqwest`).
2.  **API Call:** Send a POST request to the LLM provider (e.g., Google AI Studio API for Gemini).
    *   **Payload:** Construct the prompt JSON including the `SYSTEM_PROMPT` + `Context` + `Input`.
3.  **Parsing:** Deserialize the JSON response into the `LlmAnalysis` struct.

## 5. Definition of Done
1.  `docker-compose up` starts a Postgres DB with vector support.
2.  App reads `.env` on startup.
3.  `cargo run` connects to DB successfully.
4.  Incoming Telegram messages trigger a real LLM call.
5.  Results are saved to Postgres (verifiable via `psql`).
