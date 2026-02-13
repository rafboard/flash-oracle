use crate::storage::{StructuredStore, VectorStore};
use anyhow::Result;
use async_trait::async_trait;
use serde_json::Value;
use sqlx::postgres::PgPool;
use sqlx::Row;
use uuid::Uuid;

#[derive(Clone)]
pub struct PostgresStore {
    pool: PgPool,
}

impl PostgresStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl StructuredStore for PostgresStore {
    async fn save_signal(&self, stimulus_id: Uuid, data: &Value) -> Result<()> {
        let signal_id = Uuid::new_v4();

        // Extract metadata
        let event_type = data
            .get("category")
            .and_then(|v| v.as_str())
            .unwrap_or("UNKNOWN");
        let priority = if data
            .get("action_required")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            "HIGH"
        } else {
            "LOW"
        };

        sqlx::query(
            r#"
            INSERT INTO signals (id, related_stimulus_id, event_type, priority, payload)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(signal_id)
        .bind(stimulus_id)
        .bind(event_type)
        .bind(priority)
        .bind(data)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[async_trait]
impl VectorStore for PostgresStore {
    async fn search(&self, query_embedding: &[f32]) -> Result<String> {
        // Use L2 distance (<->) or Cosine (<=>)
        // Format vector as string for sqlx if not using strong types
        let vector_str = format!(
            "[{}]",
            query_embedding
                .iter()
                .map(|f| f.to_string())
                .collect::<Vec<_>>()
                .join(",")
        );

        // Select top 3 similar contexts
        // Using sqlx::query here avoids compile-time DB checks
        let rows = sqlx::query(
            r#"
            SELECT content 
            FROM embeddings 
            ORDER BY vector <-> $1::vector 
            LIMIT 3
            "#,
        )
        .bind(vector_str)
        .fetch_all(&self.pool)
        .await?;

        // Combine contents
        let context = rows
            .into_iter()
            .map(|r| r.get::<String, _>("content"))
            .collect::<Vec<String>>()
            .join("\n---\n");

        Ok(context)
    }

    async fn save_embedding(&self, stimulus_id: Uuid, content: &str, vector: &[f32]) -> Result<()> {
        let embedding_id = Uuid::new_v4();
        let vector_str = format!(
            "[{}]",
            vector
                .iter()
                .map(|f| f.to_string())
                .collect::<Vec<_>>()
                .join(",")
        );

        sqlx::query(
            r#"
            INSERT INTO embeddings (id, stimulus_id, content, vector)
            VALUES ($1, $2, $3, $4::vector)
            "#,
        )
        .bind(embedding_id)
        .bind(stimulus_id)
        .bind(content)
        .bind(vector_str)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
