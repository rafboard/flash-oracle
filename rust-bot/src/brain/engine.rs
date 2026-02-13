use crate::brain::embeddings::EmbeddingClient;
use crate::brain::prompts::SYSTEM_PROMPT;
use crate::core::Stimulus;
use crate::storage::{StructuredStore, VectorStore};
use anyhow::Result;
use axum::body;
use reqwest::Client;
use serde_json::json;
use std::env;
use std::time::Instant;

#[derive(serde::Deserialize, serde::Serialize, Debug)]
pub struct LlmAnalysis {
    pub is_relevant: bool,
    pub category: String,
    pub entities: Vec<String>,
    pub sentiment_score: f32,
    pub summary: String,
    pub action_required: bool,
}

pub struct CognitiveEngine<V: VectorStore, S: StructuredStore> {
    vector_store: V,
    structured_store: S,
    http_client: Client,
    embedding_client: EmbeddingClient,
    api_key: String,
    model: String,
    provider: String,
}

impl<V: VectorStore, S: StructuredStore> CognitiveEngine<V, S> {
    pub fn new(vector_store: V, structured_store: S) -> Self {
        let api_key = env::var("LLM_API_KEY").expect("LLM_API_KEY must be set");
        let model = env::var("LLM_MODEL").unwrap_or_else(|_| "gemini-1.5-flash".to_string());
        // Default to "google" for backward compatibility if not set
        let provider = env::var("LLM_PROVIDER").unwrap_or_else(|_| "google".to_string());

        Self {
            vector_store,
            structured_store,
            http_client: Client::new(),
            embedding_client: EmbeddingClient::new(),
            api_key,
            model,
            provider,
        }
    }

    pub async fn process(&self, stimulus: Stimulus) -> Result<()> {
        tracing::info!("Processing stimulus: {}", stimulus.id);

        // 1. Embedding Phase
        // Generate embedding for current stimulus
        let stimulus_embedding = self.embedding_client.embed(&stimulus.content_text).await?;

        // 2. Recall Phase (RAG)
        // Search using the generated vector
        let context = self
            .vector_store
            .search(&stimulus_embedding)
            .await
            .unwrap_or_default();

        // 3. Reasoning Phase (LLM Call)
        // Construct Prompt
        let prompt = format!(
            "{}\n\nCONTEXT:\n{}\n\nINPUT:\n{}",
            SYSTEM_PROMPT,
            if context.is_empty() {
                "No related history."
            } else {
                &context
            },
            stimulus.content_text
        );

        // Call Gemini API
        let url = format!(
            "https://generativelanguage.googleapis.com/v1/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let body = json!({
            "contents": [{
                "parts": [{
                    "text": prompt
                }]
            }]
            // generationConfig removed for gemini-pro compatibility (v1/v1beta)
        });

        let llm_start = Instant::now();
        let response = self.http_client.post(&url).json(&body).send().await?;
        let duration = llm_start.elapsed().as_secs_f64();

        metrics::histogram!(
            "brain_llm_request_duration_seconds",
            duration,
            "provider" => self.provider.clone(),
            "model" => self.model.clone()
        );

        if !response.status().is_success() {
            let error_text = response.text().await?;
            tracing::error!("LLM API Error: {}", error_text);
            return Err(anyhow::anyhow!("LLM request failed: {}", error_text));
        }

        let resp_json: serde_json::Value = response.json().await?;

        // Extract JSON string from Gemini response structure
        let raw_text = resp_json["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid Gemini response: {:?}", resp_json))?;

        // Clean potential markdown blocks (common with gemini-pro)
        let clean_text = raw_text
            .replace("```json", "")
            .replace("```", "")
            .trim()
            .to_string();

        // Parse extracted JSON text
        let analysis: LlmAnalysis = serde_json::from_str(&clean_text)?;

        tracing::info!("Analysis Result: {:?}", analysis);

        // 4. Dual Storage Phase
        if analysis.action_required {
            // Save Signal (Structured) - Now properly linked with stimulus.id
            let json_data = serde_json::to_value(&analysis)?;
            self.structured_store
                .save_signal(stimulus.id, &json_data)
                .await?;

            // Save Embedding (Vector) - Now using real embedding
            self.vector_store
                .save_embedding(stimulus.id, &stimulus.content_text, &stimulus_embedding)
                .await?;
        }

        Ok(())
    }
}
