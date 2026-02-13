# Flash Oracle Bot ⚡️🧠

A high-performance Telegram Signals Analysis Bot written in Rust.
It ingests messages, filters them using fuzzy logic, analyzes them with an LLM (brain), and persists structured insights and vector embeddings to Postgres.

## 🏗 Infrastructure Overview

The system runs on a unified Docker network with 4 key services:

| Service | Container Name | Port | Description |
| :--- | :--- | :--- | :--- |
| **App** | `flash_oracle_bot` | `3000` | The Rust application. Exposes `/metrics` for Prometheus. |
| **Database** | `flash_oracle_db` | `5432` | PostgreSQL 16 + `pgvector`. Stores Signals, Stimuli, and Vector Embeddings. |
| **Prometheus** | `flash_oracle_prom` | `9090` | Scrapes performance metrics from the App every 5s. |
| **Grafana** | `flash_oracle_grafana`| `3001` | Visualization dashboard. (Default Creds: `admin` / `admin`). |

## 🚀 Quick Start Guide

### 1. Prerequisite: Clean State
Ensure you start fresh to avoid conflicts.
```bash
docker compose down -v
```

### 2. Build the System
Build the Rust application in release mode (uses `rustlang/rust:nightly`).
```bash
docker compose build
```

### 3. Telegram Authentication (Critical Step) 🔑
The bot requires an interactive login to generate a session file. Since Docker runs in the background, you must use the helper script.

**Run the auth script:**
```bash
./scripts/auth_telegram.sh
```
1.  Enter your **Phone Number** and the **Login Code** you receive on Telegram.
2.  Wait until you see the log: `Listening for stimuli...`
3.  Press **Ctrl+C** to stop the script.
4.  *Success:* A `telegram.db` file will be created in your project root.

### 4. Launch the Stack
Start all services in the background. The bot will pick up the `telegram.db` file and log in automatically.
```bash
docker compose up -d
```

## 📊 Verification

*   **Check Logs:**
    ```bash
    docker compose logs -f app
    ```
    *Expectation:* You should see "Listening for stimuli..." and **no restart loops**.

*   **View Metrics:** [http://localhost:3000/metrics](http://localhost:3000/metrics)
*   **View Grafana:** [http://localhost:3001](http://localhost:3001)

## 🛠 Configuration Notes

*   **Database Connection:**
    *   Locally (Rust): Uses `.env` -> `localhost:5432`.
    *   Docker (App): Uses `DATABASE_URL` override in `docker-compose.yml` -> `db:5432`.
*   **Session Persistence:**
    *   The `telegram.db` file holds your session.
    *   It is bind-mounted into the container at `/usr/local/bin/telegram.db`.

## 🧪 Testing Ingestion

To verify the bot is listening correctly:

1.  **Check Startup Logs:**
    Look for: `✅ Ingestor is watching X channels` and the list of IDs.
    *   If you see "Could not resolve channel", ensure the **account running the bot has joined that channel/group**.

2.  **Send a Test Message:**
    *   Add a test channel to `channels.json` (e.g., a group you are in).
    *   Restart the bot (`docker compose restart app`).
    *   Link the component: `Test_Flash_Ingestor` (username).
    *   Send a message in that group.
    *   **Log Output:** You should see `⚡️ MATCH: Event from Watched Channel ...`.
    *   *If ignored:* You will see `⚠️ Ignored message from untracked Chat ID...`. This means the ID resolution didn't match the incoming chat ID.
