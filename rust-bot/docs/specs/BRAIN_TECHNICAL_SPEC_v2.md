# Brain Technical Specification v2.0
**Project:** Autonomous Intelligence & Monitoring Brain
**Author:** Willy (AI Agent)
**Reviewer:** Rafa (Senior Software Eng)
**Date:** 2026-02-03

## 1. Architectural Overview

The Brain is designed as a high-throughput **Intelligence Processing Unit**. Unlike a standard chatbot, its primary goal is not just to reply, but to **ingest, filter, analyze, and store** high-volume data streams (Telegram, X/Twitter, News) to generate actionable insights.

It implements a **Tri-State Memory Architecture** to handle noise, context, and hard facts efficiently.

### High-Level Data Flow
`Stream Source` -> `Hot Buffer (Dedupe)` -> `Cognitive Processor (LLM)` -> `Dual Storage (Vector + Structured)` -> `Action/Alert`

---

## 2. The Tri-State Memory System

### 2.1 Hot Buffer (The Filter)
*   **Technology:** Redis / In-Memory Queue.
*   **Retention:** Short-term (~15-30 mins).
*   **Function:** Deduplication, velocity checks, and noise filtering.
*   **Logic:**
    *   If 50 messages arrive with >0.9 similarity in 1 minute -> Collapse into single `ViralEvent`.
    *   Discard "GM/GN", spam, and low-entropy noise.

### 2.2 Structured Store (The Signal)
*   **Technology:** SQL (PostgreSQL) or Document Store (Mongo/Firestore).
*   **Content:** Hard facts extracted from the noise.
*   **Schema Example (Signal):**
    ```json
    {
      "entity": "$ETH",
      "event_type": "PROTOCOL_EXPLOIT",
      "severity": "CRITICAL",
      "source_authority": "@VitalikButerin",
      "timestamp": 1708090000,
      "metadata": { "loss_amount": "20M", "protocol": "Curve" }
    }
    ```
*   **Use Case:** Dashboards, Triggering Trading Bots, historical stats.

### 2.3 Vector Vault (The Context)
*   **Technology:** Vector Database (Chroma/Pinecone).
*   **Content:** Embeddings of meaningful narratives, technical post-mortems, and opinions.
*   **Use Case:** RAG (Retrieval Augmented Generation). "Has this protocol been hacked before?" -> Retrieves past semantic matches.

---

## 3. Core Class Definitions

### 3.1 Ingestion & Normalization
```python
class StimulusNormalizer:
    def normalize(self, raw_payload, source_type) -> Stimulus:
        """
        Converts generic webhooks (Telegram JSON, Tweet) into a standard Stimulus object.
        """
        pass

class HotBuffer:
    async def add_and_check_virality(self, stimulus: Stimulus) -> bool:
        """
        Returns True if message should be processed.
        Returns False if it's spam or a duplicate of a recent event.
        """
        pass
```

### 3.2 The Brain (Orchestrator)
```python
class CognitiveEngine:
    def __init__(self, vector_store, structured_store):
        self.llm = LLMClient()
    
    async def process(self, stimulus: Stimulus):
        # 1. Recall related context (e.g., previous hacks of this protocol)
        related_context = await self.vector_store.search(stimulus.content)
        
        # 2. Analyze & Extract (The Thinking Step)
        analysis = await self.llm.analyze(
            prompt=ANALYSIS_PROMPT, 
            input=stimulus.content, 
            context=related_context
        )
        
        # 3. Dual Storage Strategy
        if analysis.is_actionable:
            # A. Save Hard Facts
            await self.structured_store.save_signal(analysis.extracted_data)
            
            # B. Save Narrative Context (if novel)
            await self.vector_store.save_embedding(stimulus.content)
            
            # C. Trigger External Actions
            if analysis.priority == 'HIGH':
                await ActionDispatcher.trigger_alert(analysis)
```

---

## 4. Prompt Engineering (The "Ghost")

### 4.1 System Prompt: The Analyst
Designed for high-precision extraction, not chatting.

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

## 5. Data Models

### 5.1 The Stimulus (Internal Unit)
```json
{
  "id": "uuid-v4",
  "ingested_at": "ISO8601",
  "source": "telegram_channel_123",
  "author_reputation": 0.85,
  "content_text": "URGENT: Exploit detected in...",
  "media_url": "http://..."
}
```

### 5.2 The Signal (Structured Output)
```json
{
  "signal_id": "uuid",
  "related_stimulus_id": "uuid",
  "type": "MARKET_MOVING_EVENT",
  "priority": "HIGH",
  "tags": ["hack", "defi", "urgent"],
  "payload": {
    "target": "contract_address_0x...",
    "estimated_impact": "high"
  }
}
```

---

## 6. Stack Recommendations
*   **Language:** Python 3.11+ (Asyncio native).
*   **LLM:** Gemini Pro 1.5 (Context Window) or GPT-4o (Reasoning).
*   **Vector DB:** Qdrant (High performance, Rust-based) or Chroma (Simpler).
*   **Structured DB:** PostgreSQL + JSONB (Best of both worlds).
*   **Queue:** Redis Streams.
