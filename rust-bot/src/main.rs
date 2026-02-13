use anyhow::Result;
use axum::{routing::get, Router};
use dotenv::dotenv;
use flash_oracle::{
    brain::CognitiveEngine,
    core::Stimulus,
    ingestion::{telegram::TelegramIngestor, Ingestor},
    memory::HotBuffer,
    storage::PostgresStore,
};
use metrics_exporter_prometheus::PrometheusBuilder;
use sqlx::postgres::PgPoolOptions;
use std::env;
use std::fs;
use std::future::ready;
use tokio::sync::mpsc;

#[derive(serde::Deserialize)]
struct ChannelConfig {
    channels: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    // 1. Initialize Logger
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    }
    tracing_subscriber::fmt::init();
    dotenv().ok();
    tracing::info!("Starting Flash Oracle Bot v0.1.0 🚀 (Brain v3.0 + Infra + Monitoring)");

    // 2. Monitoring Setup
    let builder = PrometheusBuilder::new();
    let handle = builder
        .install_recorder()
        .expect("failed to install recorder");

    // Serve metrics via Axum
    let app = Router::new().route("/metrics", get(move || ready(handle.render())));
    tokio::spawn(async move {
        let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
        tracing::info!("Metrics server listening on 0.0.0.0:3000/metrics");
        axum::serve(listener, app).await.unwrap();
    });

    // 3. Channels (Ingest -> Main Loop)
    let (tx, mut rx) = mpsc::channel::<Stimulus>(100);

    // 4. Components
    // Load config
    let api_id = env::var("TG_APP_API_ID")
        .expect("TG_APP_API_ID not set in .env")
        .parse::<i32>()
        .expect("TG_APP_API_ID must be an integer");
    let api_hash = env::var("TG_APP_API_HASH").expect("TG_APP_API_HASH not set in .env");
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL not set in .env");

    // Connect to Database
    tracing::info!("Connecting to Database...");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to Postgres.");

    // Initialize Stores
    let store = PostgresStore::new(pool);
    // PostgresStore is Clone (now)
    let vector_store = store.clone();
    let structured_store = store.clone();

    let brain = CognitiveEngine::new(vector_store, structured_store);
    let memory = HotBuffer::new(300); // 5 min TTL

    // Load Ingestor Config
    let channels_content =
        fs::read_to_string("channels.json").unwrap_or_else(|_| r#"{"channels":[]}"#.to_string());
    let config: ChannelConfig =
        serde_json::from_str(&channels_content).expect("Failed to parse channels.json");
    let ingestor = TelegramIngestor::new(api_id, api_hash, config.channels);

    // 5. Spawn Ingestor Task
    tracing::info!("Spawning Ingestor...");
    tokio::spawn(async move {
        if let Err(e) = ingestor.run(tx).await {
            tracing::error!("Ingestor failed: {}", e);
        }
    });

    // 6. Main Event Loop
    tracing::info!("Listening for stimuli...");
    while let Some(stimulus) = rx.recv().await {
        tracing::info!("New Stimulus Received: {}", stimulus.id);
        metrics::increment_counter!("stimulus.ingested", "source" => "telegram");

        // A. Filter (Memory)
        if !memory.check_virality(&stimulus).await {
            tracing::info!("Stimulus filtered by memory buffer (duplicate/spam).");
            metrics::increment_counter!("stimulus.filtered", "reason" => "spam_or_duplicate");
            continue;
        }

        // B. Process (Brain)
        let start = std::time::Instant::now();
        match brain.process(stimulus).await {
            Ok(_) => {
                tracing::info!("Stimulus processed successfully.");
                metrics::histogram!("brain.process_latency", start.elapsed().as_secs_f64());
                metrics::increment_counter!("brain.process_success");
            }
            Err(e) => {
                tracing::error!("Brain processing failed: {}", e);
                metrics::increment_counter!("brain.process_failure");
            }
        }
    }

    Ok(())
}
