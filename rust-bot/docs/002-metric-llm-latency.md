# Especificación Técnica: Métrica de Latencia LLM Agnostic

**Fecha:** 08 de Febrero de 2026
**Proyecto:** Flash Oracle Bot (Rust Core)
**Componente:** Cognitive Engine (`src/brain/engine.rs`)
**Autor:** Willy (AI Assistant)

## 1. Contexto y Objetivo
Actualmente, el sistema mide la latencia total del procesamiento (`brain.process_latency`), lo cual incluye la generación de embeddings, búsquedas vectoriales (RAG), latencia de red y escritura en base de datos.

Para aislar el rendimiento real del proveedor de Inteligencia Artificial (Google Gemini, OpenAI, DeepSeek, etc.), se requiere una métrica dedicada que cronometre exclusivamente la llamada HTTP al proveedor del modelo.

Esta métrica debe ser **agnóstica** al proveedor, utilizando etiquetas (labels) para diferenciar qué modelo se está utilizando en tiempo de ejecución.

## 2. Definición de la Métrica

Se utilizará un Histograma de Prometheus para capturar la distribución de latencias.

*   **Nombre de la métrica:** `brain_llm_request_duration_seconds`
*   **Tipo:** Histogram
*   **Unidad:** Segundos (float64)
*   **Labels (Etiquetas obligatorias):**
    *   `provider`: El nombre del proveedor (ej: "google", "openai", "anthropic").
    *   `model`: El identificador específico del modelo (ej: "gemini-1.5-flash", "gpt-4o").

## 3. Implementación Técnica

### Archivo a modificar
`projects/flash-oracle/rust-bot/src/brain/engine.rs`

### Cambios requeridos

1.  **Importar `Instant`:**
    Asegurar que `std::time::Instant` esté disponible.

2.  **Instrumentación en `CognitiveEngine::process`:**
    Envolver la llamada HTTP (`self.http_client.post...`) con un cronómetro `Instant`.

3.  **Registro de la métrica:**
    Usar el crate `metrics` para registrar el histograma, inyectando las etiquetas dinámicamente basadas en la configuración del struct.

### Snippet de Código (Referencia)

```rust
// ... imports existentes
use std::time::Instant;

// ... dentro del método process() ...

        // 3. Reasoning Phase (LLM Call)
        
        // [INICIO DE MEDICIÓN]
        let llm_start = Instant::now();

        // Ejecutar la llamada HTTP (agnóstica al cliente, aquí ejemplo con reqwest)
        let response = self.http_client
            .post(&url)
            .json(&body)
            .send()
            .await?;

        let duration = llm_start.elapsed().as_secs_f64();

        // Registrar métrica con etiquetas dinámicas
        // Nota: "provider" puede derivarse de la URL o hardcodearse si el engine es específico de Google.
        // Si CognitiveEngine es genérico, 'provider' debería ser un campo del struct.
        // Asumiendo implementación actual con Gemini:
        metrics::histogram!(
            "brain_llm_request_duration_seconds",
            "provider" => "google",
            "model" => self.model.clone(),
            duration
        );
        // [FIN DE MEDICIÓN]

        if !response.status().is_success() {
            // ... manejo de errores
        }
```

## 4. Impacto en Configuración
No se requieren cambios en variables de entorno ni `Cargo.toml`. La librería `metrics` ya soporta etiquetas dinámicas.

## 5. Verificación
Para verificar la implementación:
1.  Levantar el bot.
2.  Acceder a `http://localhost:3000/metrics`.
3.  Buscar la clave `brain_llm_request_duration_seconds_bucket`.
4.  Confirmar que las etiquetas `{provider="google", model="..."}` están presentes.
