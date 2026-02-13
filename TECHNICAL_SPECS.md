# Flash Oracle: Documentación Técnica y Arquitectura

## 1. Visión General del Sistema

El sistema "Flash Oracle" es un bot de arbitraje de información diseñado para operar en mercados de predicción (Polymarket) explotando la latencia entre la publicación de una noticia de alto impacto y el ajuste de precios en el mercado.

### Flujo de Datos
`[Fuente Externa] -> [Ingesta] -> [Análisis IA] -> [Motor de Decisión] -> [Ejecución Polymarket]`

---

## 2. Diagramas de Arquitectura

### 2.1 Diagrama de Componentes (Mermaid)

```mermaid
C4Context
    title Arquitectura de Sistema - Flash Oracle

    Person(admin, "Administrador", "Configura mercados y supervisa operaciones")
    System_Ext(twitter, "Twitter/X API", "Fuente de noticias en tiempo real")
    System_Ext(polymarket, "Polymarket API (CLOB)", "Mercado de predicciones (Polygon)")
    System_Ext(llm, "LLM Provider", "Gemini/OpenAI/Groq (Inferencia rápida)")

    Container_Boundary(bot, "Flash Oracle Bot") {
        Component(ingester, "Ingestion Service", "Node.js", "Escucha streams de Twitter/Webhooks")
        Component(analyzer, "AI Analyzer", "Python/Node", "Procesa texto natural -> JSON estructurado (Score/Sentiment)")
        Component(strategy, "Strategy Engine", "Node.js", "Calcula EV, Kelly Criterion y decide Size")
        Component(executor, "Execution Service", "Node.js/Ethers", "Firma transacciones y gestiona órdenes en CLOB")
        ComponentDb(db, "Redis/Local DB", "In-Memory", "Caché de mercados activos y estado de órdenes")
    }

    Rel(twitter, ingester, "Stream Tweets", "HTTPS/WebSocket")
    Rel(ingester, analyzer, "Raw Text", "Internal Event")
    Rel(analyzer, llm, "Prompt + Context", "API REST")
    Rel(llm, analyzer, "Structured JSON", "API REST")
    Rel(analyzer, strategy, "Impact Signal", "Internal Event")
    Rel(strategy, db, "Get Active Markets", "Redis")
    Rel(polymarket, strategy, "Get Orderbook", "REST/WS")
    Rel(strategy, executor, "Submit Order", "Internal Call")
    Rel(executor, polymarket, "Signed Tx", "Ethers.js")
```

### 2.2 Diagrama de Secuencia (Flujo de una Operación)

```mermaid
sequenceDiagram
    participant Fuente as Twitter/News
    participant Bot as Ingesta + AI
    participant Market as Polymarket (CLOB)
    participant Wallet as EOA (User Wallet)

    Fuente->>Bot: 📢 Nuevo Tweet: "SEC aprueba ETF"
    Note over Bot: T=0ms
    Bot->>Bot: 🧠 Análisis LLM (Inferencia)
    Bot->>Bot: Resultado: {impact: 95, sentiment: BULLISH}
    Note over Bot: T=400ms
    Bot->>Market: 🔍 GET /book?market=ETF_APPROVAL
    Market-->>Bot: Orderbook: Best Ask = $0.30
    Bot->>Bot: 🧮 Cálculo EV: (0.95 * 1.00) - 0.30 = +0.65 EV
    Bot->>Wallet: ✍️ Firmar Orden (Limit Buy @ $0.35)
    Wallet-->>Bot: Firma (EIP-712)
    Bot->>Market: 🚀 POST /order (Signed)
    Note over Market: T=600ms (Total Latency)
    Market-->>Bot: ✅ Order Filled
```

---

## 3. Especificación Técnica de Componentes

### 3.1 Módulo de Ingesta (The Ears)
- **Responsabilidad:** Escuchar fuentes de datos con mínima latencia.
- **Tecnología:** Node.js (por su manejo asíncrono de I/O) o Go.
- **Fuentes Soportadas:**
    - Twitter API v2 (Filtered Stream).
    - RSS Feeds (Polling agresivo < 1s).
    - Webhooks personalizados (para servicios como CryptoPanic).
- **Output:** Objeto `Event` normalizado `{ source: "twitter", text: "...", timestamp: 123456789 }`.

### 3.2 Módulo de Análisis (The Brain)
- **Responsabilidad:** Determinar relevancia y dirección del mercado.
- **Modelo:** Modelos pequeños y rápidos (ej: Llama-3-8b-Groq, Gemini Flash, GPT-3.5-Turbo).
- **Prompting:** Few-shot prompting con ejemplos de noticias pasadas y sus efectos.
- **Output:**
    ```json
    {
      "market_id_ref": "etf_approval_2024",
      "relevance": 0.95,
      "direction": "YES",
      "confidence": "HIGH"
    }
    ```

### 3.3 Motor de Estrategia (The Gut)
- **Responsabilidad:** Decidir si operar y cuánto apostar.
- **Lógica:**
    - Mantiene en memoria (`Redis`) la lista de mercados activos y sus IDs.
    - Compara `relevance` de la IA con el precio actual del `Orderbook`.
    - Aplica gestión de riesgo (Kelly Criterion fraccional o Stake fijo para MVP).
- **Seguridad:** "Kill Switch" si el *drawdown* diario supera X%.

### 3.4 Ejecutor (The Hands)
- **Responsabilidad:** Interactuar con la blockchain/CLOB.
- **API:** Polymarket CLOB API (Central Limit Order Book).
- **Auth:** Requiere Proxy Wallet en Polygon para operar sin gas (meta-transacciones) y firma local EIP-712.
- **Librerías:** `ethers.js`, `@polymarket/clob-client`.

---

## 4. Requisitos Previos (Setup)
1.  **Cuenta Polymarket:** Con Proxy Wallet activado.
2.  **Fondos:** USDC (Polygon Network).
3.  **Entorno:** Servidor con baja latencia (preferiblemente cerca de AWS us-east-1 o donde se aloje el CLOB de Polymarket).
4.  **APIs:**
    - OpenAI/Anthropic/Google/Groq API Key.
    - Twitter API Key (Elevated access recomendado).
