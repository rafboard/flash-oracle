# Flash Oracle ⚡️🧠

High-frequency prediction market arbitrage bot. Detects market-moving news and executes trades on Polymarket before price adjustment.

```
┌──────────────┐    ┌──────────────┐    ┌──────────────┐    ┌──────────────┐
│   Telegram   │───▶│     AI       │───▶│   Strategy   │───▶│  Polymarket  │
│   Channels   │    │    Brain     │    │    Engine    │    │     CLOB     │
└──────────────┘    └──────────────┘    └──────────────┘    └──────────────┘
                           │                                              
                           ▼                                              
                    ┌──────────────┐                                      
                    │   Postgres   │                                      
                    │  + pgvector  │                                      
                    └──────────────┘                                      
```

## 🚀 Quick Start

```bash
cd rust-bot

# 1. Set up environment
cp .env.example .env  # Edit with your keys

# 2. Start infrastructure
docker-compose up -d db loki prometheus grafana

# 3. Run database migrations
sqlx migrate run

# 4. Authenticate Telegram (first time only)
./scripts/auth_telegram.sh

# 5. Start the bot
docker-compose up -d
```

## 📚 Documentation

| Document | Description |
|----------|-------------|
| [ROADMAP_MVP_PREDICTION_BOT.md](ROADMAP_MVP_PREDICTION_BOT.md) | Original project roadmap |
| [TECHNICAL_SPECS.md](TECHNICAL_SPECS.md) | Architecture and technical specifications |
| [rust-bot/README.md](rust-bot/README.md) | Bot-specific setup and usage |
| [agent/docs/AGENTS.md](agent/docs/AGENTS.md) | **Multi-agent development registry** |
| [TASKS.md](TASKS.md) | **Task queue and priorities** |
| [agent/docs/RULES.md](agent/docs/RULES.md) | **Agent rules (mandatory)** |
| [agent/docs/AGENT_QUICKSTART.md](agent/docs/AGENT_QUICKSTART.md) | **Quick start for new agents** |
| [docs/MULTI_AGENT_SETUP.md](docs/MULTI_AGENT_SETUP.md) | Multi-agent coordination guide |

## 🤖 Multi-Agent Development

This project uses **6 specialized AI agents** working in parallel:

| Agent | Domain | Current Status |
|-------|--------|----------------|
| @ingestion-agent | Telegram/Twitter sources | 🟢 Active |
| @brain-agent | LLM/Embeddings | 🟢 Active |
| @storage-agent | Postgres/pgvector | 🟢 Active |
| @execution-agent | Polymarket/Trading | 🟡 Blocked |
| @infrastructure-agent | Docker/Monitoring | 🟢 Active |
| @integration-agent | Tests/QA | 🟢 Active |

**New agent?** Start here: [agent/docs/AGENT_QUICKSTART.md](agent/docs/AGENT_QUICKSTART.md)

## 🏗 Architecture

### Pipeline Flow
```
Telegram Channels → Ingestor → HotBuffer → CognitiveEngine → Storage
                                          ↓
                                    LLM (Gemini)
                                          ↓
                                    Embedding (3072-dim)
                                          ↓
                                    Signal → Execution (optional)
```

### Tech Stack
- **Language:** Rust (async/await)
- **Database:** PostgreSQL 16 + pgvector
- **LLM:** Google Gemini (embeddings + generation)
- **Monitoring:** Prometheus + Grafana + Loki
- **Deployment:** Docker Compose

### Key Components

| Component | Module | Description |
|-----------|--------|-------------|
| Ingestion | `src/ingestion/` | Telegram MTProto client |
| Brain | `src/brain/` | LLM client, embeddings, RAG |
| Memory | `src/memory/` | Hot buffer deduplication |
| Storage | `src/storage/` | Postgres with vector search |
| Execution | `src/execution/` | Polymarket CLOB client |
| Strategy | `src/strategy/` | Trading decisions |

## 🛠 Development

### Prerequisites
- Rust 1.75+
- Docker & Docker Compose
- PostgreSQL 16 (or use Docker)

### Running Tests
```bash
cd rust-bot
cargo test

# Run specific test
cargo test test_gemini_api

# Check compliance
./agent/scripts/check_rules.sh
```

### Adding a Feature
```bash
# 1. Identify your agent domain
cat agent/docs/AGENTS.md

# 2. Pick a task
cat TASKS.md

# 3. Create branch
./agent/scripts/agent_dispatch.sh <agent> checkout <feature-name>

# 4. Code with tests
# 5. Submit
./agent/scripts/agent_dispatch.sh <agent> submit
```

## 📊 Monitoring

| Service | URL | Description |
|---------|-----|-------------|
| Metrics | http://localhost:3000/metrics | Prometheus metrics |
| Grafana | http://localhost:3001 | Dashboards |
| Prometheus | http://localhost:9090 | Metric storage |

### Key Metrics
- `stimulus.ingested` - Messages processed
- `brain_llm_request_duration_seconds` - LLM latency
- `brain.process_latency` - End-to-end processing
- `clob_orders_total` - Trading activity

## ⚠️ Safety & Security

- **Never commit `.env` files** - contains secrets
- **Never commit `telegram.db`** - contains session data
- **Never log private keys** - use `tracing` carefully
- **Paper trading first** - before live trading

See [agent/docs/RULES.md](agent/docs/RULES.md) for complete security guidelines.

## 📋 Project Status

### Implemented ✅
- [x] Telegram MTProto ingestion (62 channels)
- [x] Hot buffer fuzzy deduplication
- [x] Gemini LLM integration
- [x] 3072-dim embeddings + RAG
- [x] Postgres + pgvector storage
- [x] Polymarket CLOB client with tests
- [x] Prometheus/Grafana/Loki monitoring
- [x] Docker Compose infrastructure

### In Progress 🚧
- [ ] Twitter API integration
- [ ] Paper trading mode
- [ ] Kelly Criterion position sizing

### Planned 📋
- [ ] Live trading with real funds
- [ ] Multi-model ensemble
- [ ] Automated strategy optimization

See [TASKS.md](TASKS.md) for detailed task breakdown.

## 📱 Telegram Notifications

Get notified when agents complete their work!

```bash
# Setup notifications (one time)
./scripts/notify.sh setup

# Test notifications
./scripts/notify.sh test

# Watch agents and get notified
./scripts/notify.sh watch

# Start all agents with notifications
./scripts/start_with_notifications.sh
```

**You'll receive messages like:**
```
🧠 @brain-agent completed!
✅ Task finished
📊 6 commits

🎉 All Agents Complete!
📊 Total commits: 49
⏱ Duration: 45s
```

See [NOTIFICATIONS.md](NOTIFICATIONS.md) for setup guide.

---

## 🤝 Contributing

This project uses multi-agent development. Each agent owns a specific domain:

1. Read [agent/docs/AGENTS.md](agent/docs/AGENTS.md) to understand domains
2. Read [agent/docs/RULES.md](agent/docs/RULES.md) for development rules
3. Pick a task from [TASKS.md](TASKS.md)
4. Follow the workflow in [agent/docs/AGENT_QUICKSTART.md](agent/docs/AGENT_QUICKSTART.md)

## 📄 License

Private project - All rights reserved.

---

**Questions?** Check the [docs/](docs/) directory or ask @integration-agent.
