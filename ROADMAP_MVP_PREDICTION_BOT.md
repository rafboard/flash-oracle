# 🚀 Roadmap: Prediction Market Arbitrage Bot (MVP)

**Objetivo:** Crear un bot autónomo que detecte noticias de alto impacto y opere en Polymarket antes de que el mercado ajuste las cuotas.
**Stack:** Node.js/Python (Backend), LLM (Cerebro), Polymarket API (Ejecución), Twitter/News API (Ingesta).
**Tiempo estimado MVP:** 2-3 semanas (dedicación parcial).

---

## 📅 Fase 1: Infraestructura y Datos (Semana 1 - Días 1-3)
*El objetivo es tener "ojos y oídos" y capacidad de disparar.*

### Tareas Rafa (Humano):
- [ ] **Setup Wallet:** Crear wallet dedicada (Polygon) y fondear con USDC (poco, para tests).
- [ ] **Polymarket API Keys:** Obtener API Key y Proxy Wallet (necesario para operar sin firmar cada tx manualmente en Metamask).
- [ ] **Twitter/X API:** Conseguir acceso a API (o configurar scraper tipo `snscrape` si vamos low-cost/guerilla).
- [ ] **News API:** Buscar proveedor rápido (ej: CryptoPanic API, Bloomberg Terminal si tienes acceso, o RSS rápidos).

### Tareas Willy (IA):
- [ ] **Estructura del Proyecto:** Generar esqueleto del código (Node.js/Python).
- [ ] **Módulo de Ingesta:** Crear scripts para escuchar webhooks/streams de noticias.

---

## 🧠 Fase 2: El Cerebro IA (Semana 1 - Días 4-7)
*El objetivo es que la IA entienda si una noticia mueve la aguja.*

### Tareas Conjuntas:
- [ ] **Definición de Mercados:** Elegir 2-3 nichos para el MVP (ej: "Aprobación ETFs", "Elecciones USA", "Tipos de Interés Fed"). No intentar abarcar todo.
- [ ] **Prompt Engineering:** Diseñar el prompt del sistema.
    - *Input:* Texto de la noticia + Pregunta del mercado.
    - *Output esperado:* JSON `{ "impact_score": 0-100, "sentiment": "bullish/bearish", "confidence": "high/med/low" }`.

### Tareas Rafa:
- [ ] **Test de Latencia:** Medir cuánto tardamos desde "Tweet publicado" hasta "JSON generado". Optimizar (usar modelos "Flash" o "Turbo").

---

## 🔫 Fase 3: Ejecución y Lógica de Negocio (Semana 2)
*Conectar el cerebro al gatillo.*

### Tareas Rafa:
- [ ] **Cliente Polymarket (CLOB):** Implementar la conexión al libro de órdenes (Order Book). *Nota: Usar el CLOB API, no el AMM, para menor slippage.*
- [ ] **Lógica de Betting:**
    - `IF impact_score > 80 AND confidence == 'high':`
    - `Calcula Fair Price.`
    - `IF Market Price < Fair Price - Margin:` -> **BUY**.

### Tareas Willy:
- [ ] **Simulación (Backtesting manual):** Coger noticias pasadas y ver qué habría decidido el bot. Ajustar los umbrales del prompt.

---

## 🚦 Fase 4: Dry Run & Go Live (Semana 3)
*Pruebas de fuego.*

- [ ] **Paper Trading:** Correr el bot en vivo pero con `amount: 0` (o logs) durante 2-3 días.
- [ ] **Análisis de Logs:** ¿Llegamos antes que el mercado? ¿O la cuota ya se había movido?
- [ ] **Go Live:** Encender con capital mínimo ($50-$100 por trade).

---

## 🛠️ Arquitectura del Sistema

```mermaid
graph TD
    A[Fuentes: Twitter/News] -->|Stream en TR| B(Ingesta Service)
    B -->|Texto crudo| C{AI Analyzer Node}
    C -->|Prompt Context| D[LLM API (Fast)]
    D -->|JSON: Score & Sentiment| C
    C -->|Señal de Trading| E[Strategy Engine]
    F[Polymarket API] -->|Precios actuales| E
    E -->|Orden de Compra/Venta| F
    E -->|Log & Notificación| G[WhatsApp/Telegram]
```

## 📝 Primeros Pasos para TI (Action Items Inmediatos)

1.  **Define el Nicho:** ¿En qué eres experto o qué mercados te gustan más? (Crypto, Política, Deportes, Economía).
2.  **Consigue las llaves:** Necesitamos acceso a datos (Twitter/News) y acceso al mercado (Polymarket API).
3.  **Repo:** Crea un repo en GitHub e invítame (o trabajamos en local y yo te paso código).

¿Empezamos por la Fase 1?
