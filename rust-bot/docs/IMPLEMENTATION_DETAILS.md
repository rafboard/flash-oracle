# Flash Oracle (Rust Implementation)

Este proyecto es una implementación de alta frecuencia del bot de arbitraje de información.

## 🏗️ Arquitectura del Código

El proyecto sigue una arquitectura modular "Pipeline":

`Ingest` -> `Brain` -> `Strategy` -> `Execution`

### Módulos (`src/`)

1.  **`ingest/`**: Responsable de obtener datos.
    *   Define el trait `Ingestor`.
    *   Actualmente usa `MockIngestor` que simula una noticia de "Aprobación de ETF" cada 10 segundos.
    *   *Futuro:* Implementar `TwitterIngestor` (WebSockets) y `NewsApiIngestor` (Polling).

2.  **`brain/`**: El cerebro de IA.
    *   Define el trait `Brain`.
    *   Actualmente `LlmBrain` simula una latencia de 500ms y devuelve siempre "BULLISH" con confianza alta (para MVP).
    *   *Futuro:* Integrar cliente HTTP real para OpenAI/Groq/Gemini.

3.  **`strategy/`**: Lógica de decisión.
    *   Recibe el análisis estructurado (`IntelligenceAnalysis`).
    *   Aplica reglas: Si `impact > 80` y `confidence == High` -> Genera señal de compra.
    *   Calcula el tamaño de la orden (ahora fijo en $100 USDC).

4.  **`execution/`**: Interacción con Blockchain/Mercado.
    *   Simula la firma y envío de la orden a Polymarket.
    *   *Futuro:* Usar `ethers-rs` para firmar mensajes EIP-712 y enviarlos a la API CLOB de Polymarket.

## 🚀 Cómo Ejecutarlo

Necesitas tener **Rust** instalado (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`).

1.  Entra en la carpeta:
    ```bash
    cd projects/flash-oracle/rust-bot
    ```

2.  Ejecuta el bot:
    ```bash
    cargo run
    ```

Verás logs coloreados mostrando cómo fluye la información:
1.  Ingestor genera noticia falsa.
2.  Brain la analiza.
3.  Strategy detecta oportunidad.
4.  Executor "ejecuta" la orden.

## 🧪 Tests

Para correr los tests unitarios (cuando los añadamos a cada módulo):
```bash
cargo test
```
