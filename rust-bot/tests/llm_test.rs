use anyhow::Result;
use dotenv::dotenv;
use reqwest::Client;
use serde_json::json;
use std::env;

#[derive(serde::Deserialize, Debug)]
struct LlmAnalysis {
    #[allow(dead_code)]
    is_relevant: bool,
    #[allow(dead_code)]
    summary: String,
}

#[tokio::test]
async fn test_gemini_api_native_request() -> Result<()> {
    // 1. Setup
    dotenv().ok();
    let api_key = env::var("LLM_API_KEY").expect("LLM_API_KEY must be set in .env");
    let model = env::var("LLM_MODEL").unwrap_or_else(|_| "gemini-pro".to_string());

    println!("Testing Model: {}", model);

    let client = Client::new();
    let url = format!(
        "https://generativelanguage.googleapis.com/v1/models/{}:generateContent?key={}",
        model, api_key
    );

    // 2. Body - mimicking the proposed fix (NO response_mime_type)
    let prompt = r#"
    Analyze this text and return JSON only:
    {
        "is_relevant": true,
        "category": "Market",
        "entities": ["BTC"],
        "sentiment_score": 0.9,
        "summary": "Bitcoin is up.",
        "action_required": false
    }
    
    TEXT: Bitcoin is pumping!
    "#;

    let body = json!({
        "contents": [{
            "parts": [{
                "text": prompt
            }]
        }],
        // "generationConfig": { "response_mime_type": "application/json" } // REMOVED
    });

    println!("Sending request to: {}", url);

    // 3. Request
    let response = client.post(&url).json(&body).send().await?;

    if !response.status().is_success() {
        let error_text = response.text().await?;
        println!("API Error: {}", error_text);
        panic!("API Request Failed");
    }

    let resp_json: serde_json::Value = response.json().await?;
    println!("Raw Response: {:?}", resp_json);

    // 4. Extraction & Robust Parsing
    let raw_text = resp_json["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid response"))?;

    println!("Model Output: {}", raw_text);

    // Clean markdown if present
    let clean_text = raw_text
        .replace("```json", "")
        .replace("```", "")
        .trim()
        .to_string();

    // Parse
    let _analysis: LlmAnalysis = serde_json::from_str(&clean_text)?;
    println!("Successfully parsed JSON!");

    Ok(())
}
