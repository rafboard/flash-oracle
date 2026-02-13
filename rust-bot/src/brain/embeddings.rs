use anyhow::Result;
use reqwest::Client;
use serde_json::json;
use std::env;

pub struct EmbeddingClient {
    http_client: Client,
    api_key: String,
    model: String,
}

impl EmbeddingClient {
    pub fn new() -> Self {
        let api_key = env::var("LLM_API_KEY").expect("LLM_API_KEY must be set");
        // default to text-embedding-004 if not specified, though env var might be LLM_MODEL which is for generation upon
        // better to likely separate or just hardcode embedding model for now as per spec
        // default to gemini-embedding-001 as it supports embedContent on v1beta
        let model = "gemini-embedding-001".to_string();

        Self {
            http_client: Client::new(),
            api_key,
            model,
        }
    }

    pub async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:embedContent?key={}",
            self.model, self.api_key
        );

        let body = json!({
            "content": {
                "parts": [{
                    "text": text
                }]
            }
        });

        let response = self.http_client.post(&url).json(&body).send().await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            tracing::error!("Embedding API Error: {}", error_text);
            return Err(anyhow::anyhow!("Embedding request failed: {}", error_text));
        }

        let resp_json: serde_json::Value = response.json().await?;

        // Extract values
        // { "embedding": { "values": [0.1, ...] } }
        let values = resp_json["embedding"]["values"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Invalid embedding response format"))?;

        let vector: Vec<f32> = values
            .iter()
            .filter_map(|v| v.as_f64().map(|f| f as f32))
            .collect();

        Ok(vector)
    }
}
