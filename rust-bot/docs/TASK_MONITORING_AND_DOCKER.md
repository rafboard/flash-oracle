# Technical Task: Dockerization & Full-Stack Monitoring

**Status:** Pending Implementation
**Target Modules:** `docker/`, `src/main.rs`, `Cargo.toml`
**Goal:** Containerize the Rust application and integrate a Grafana+Prometheus monitoring stack for both Infrastructure and Business metrics.

## 1. Architecture Overview
All components will run in a unified `docker-compose` network.

*   **`flash-bot`**: The Rust application. Exposes HTTP port `3000` for `/metrics` and `/health`.
*   **`db`**: PostgreSQL + pgvector (Already exists).
*   **`prometheus`**: Scrapes `flash-bot:3000/metrics` every 5s.
*   **`grafana`**: Visualizes data from `prometheus` (Latency, RAM) and `db` (Signals, Business Data).

## 2. Dockerization (The Bot)

### 2.1 `Dockerfile`
Create a multi-stage `Dockerfile` in the root of `rust-bot`.
*   **Builder:** `rust:latest` (Compiles the binary).
*   **Runtime:** `debian:bookworm-slim` (Minimal runtime, installs `ca-certificates` and `libssl`).
*   **Entrypoint:** `./flash-oracle`.

### 2.2 `docker-compose.yml` Update
Add the new services and link networks.

```yaml
services:
  app:
    build: .
    ports: ["3000:3000"] # For metrics
    env_file: .env
    depends_on:
      db:
        condition: service_healthy

  prometheus:
    image: prom/prometheus
    volumes:
      - ./config/prometheus.yml:/etc/prometheus/prometheus.yml
    ports: ["9090:9090"]

  grafana:
    image: grafana/grafana
    ports: ["3001:3000"]
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
    depends_on:
      - prometheus
      - db
```

## 3. Monitoring Implementation (Rust Code)

We need to expose a `/metrics` endpoint and instrument the code.

### 3.1 Dependencies (`Cargo.toml`)
```toml
[dependencies]
metrics = "0.21"
metrics-exporter-prometheus = "0.12"
axum = "0.7" # To serve the endpoint
tokio = { version = "1", features = ["full"] }
```

### 3.2 Metrics Server (`src/main.rs`)
Launch a background HTTP server (Axum) alongside the main logic loop.

```rust
// Initialize Recorder
let builder = PrometheusBuilder::new();
let handle = builder.install_recorder().expect("failed to install recorder");

// Serve via Axum
let app = Router::new().route("/metrics", get(move || ready(handle.render())));
tokio::spawn(async move {
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
});
```

### 3.3 Instrumentation Points
Add calls to `metrics::increment_counter!` and `metrics::histogram!` in critical paths.

1.  **Ingestion:** `metrics::increment_counter!("stimulus.ingested", "source" => "telegram");`
2.  **Brain:**
    *   `metrics::histogram!("llm.latency", start.elapsed().as_secs_f64());`
    *   `metrics::increment_counter!("llm.tokens", "model" => "gemini");`
3.  **Strategy:** `metrics::increment_counter!("signals.generated", "priority" => "high");`

## 4. Configuration Files

### 4.1 `config/prometheus.yml`
Configure Prometheus to scrape the app.
```yaml
scrape_configs:
  - job_name: 'flash-bot'
    static_configs:
      - targets: ['app:3000']
```

## 5. Definition of Done
1.  Running `docker-compose up --build` starts 4 containers (app, db, prom, grafana).
2.  Grafana (localhost:3001) is accessible.
3.  PostgreSQL Datasource is connected in Grafana (password from .env).
4.  Sending a message to the bot increases the "Ingested Messages" counter in Prometheus.
