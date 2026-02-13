# Especificación Técnica: Suite de Tests para Polymarket Client

**Fecha:** 09 de Febrero de 2026
**Componente:** `src/execution/polymarket.rs`
**Objetivo:** Garantizar la robustez, corrección lógica y manejo de errores del cliente de ejecución sin arriesgar fondos reales ni depender de la disponibilidad de la API de Polymarket.

## 1. Estrategia de Testing

Dado que `PolymarketClient` interactúa con una API financiera externa (CLOB) y maneja firmas criptográficas, la estrategia se dividirá en:

1.  **Unit Tests (Offline):** Validar la lógica de negocio interna (cálculo de mid-price, validación de argumentos).
2.  **Integration Tests (Mocked HTTP):** Simular las respuestas de la API de Polymarket para verificar que el cliente maneja correctamente los flujos de éxito y error (200 OK, 400 Bad Request, 500 Server Error).

**No se realizarán tests "Live" (End-to-End contra la API real)** en el pipeline de CI/CD para evitar:
*   Gasto de gas/fondos (USDC/MATIC).
*   Rate limits.
*   Flaky tests por problemas de red externos.

## 2. Stack Tecnológico

*   **Framework:** `tokio::test` (para tests asíncronos).
*   **HTTP Mocking:** `wiremock` (para interceptar y simular respuestas del servidor CLOB `https://clob.polymarket.com`).
*   **Gestión de Estado:** `serial_test` (para pruebas que requieran manipular variables de entorno de forma aislada).
*   **Aserciones:** `assert_eq!`, `assert_matches!` (estándar de Rust).

## 3. Escenarios de Prueba (Test Cases)

### 3.1 Inicialización y Configuración (`fn new`)

*   **`test_init_success`**:
    *   *Setup:* Establecer `POLYMARKET_PRIVATE_KEY` con una clave válida.
    *   *Acción:* Llamar a `PolymarketClient::new()`.
    *   *Expectativa:* `Ok(client)`.
*   **`test_init_missing_key`**:
    *   *Setup:* Eliminar `POLYMARKET_PRIVATE_KEY` del entorno.
    *   *Acción:* Llamar a `PolymarketClient::new()`.
    *   *Expectativa:* `Err` conteniendo "must be set".
*   **`test_init_invalid_key_format`**:
    *   *Setup:* Establecer `POLYMARKET_PRIVATE_KEY` con basura ("patata").
    *   *Acción:* Llamar a `PolymarketClient::new()`.
    *   *Expectativa:* `Err` indicando formato inválido.

### 3.2 Consulta de Precios (`fn get_market_price`)

Se usará `wiremock` para interceptar `GET /book?token_id=...`.

*   **`test_price_calculation_midpoint`**:
    *   *Mock:* Respuesta con `best_bid: "0.40"`, `best_ask: "0.60"`.
    *   *Expectativa:* Retornar `0.50` ((0.4+0.6)/2).
*   **`test_price_calculation_empty_book`**:
    *   *Mock:* Respuesta con arrays `bids` y `asks` vacíos.
    *   *Expectativa:* Manejo grácil (retornar 0.5 o un error específico, según definición de negocio). *Revisar implementación actual: devuelve 0.5 por defecto*.
*   **`test_price_api_error`**:
    *   *Mock:* Respuesta HTTP 500 o 429 (Too Many Requests).
    *   *Expectativa:* `Err` propagado correctamente.

### 3.3 Creación de Órdenes (`fn create_order`)

Se usará `wiremock` para interceptar `POST /order` (y la autenticación si el SDK la realiza).

*   **`test_create_market_order_success`**:
    *   *Input:* `OrderArgs { side: Buy, type: Market, amount: 100.0, ... }`.
    *   *Mock:* Respuesta HTTP 200 con `{ "orderID": "0x123...", "status": "accepted" }`.
    *   *Validación:* Verificar que el ID retornado es "0x123...".
*   **`test_create_limit_order_success`**:
    *   *Input:* `OrderArgs { side: Sell, type: Limit, price: 0.75, amount: 10.0, ... }`.
    *   *Mock:* Respuesta HTTP 200 OK.
    *   *Validación:* Éxito.
*   **`test_create_order_insufficient_balance`**:
    *   *Mock:* Respuesta HTTP 400 con mensaje de error "Insufficient balance".
    *   *Expectativa:* `Err` conteniendo el mensaje de la API.
*   **`test_create_order_signing_logic`**:
    *   *Nota:* Este es un test implícito. Si `create_order` llega a hacer la llamada HTTP mockeada, significa que la firma (paso previo) funcionó sin pánicos.

## 4. Estructura de Mocks (JSON Examples)

El desarrollador deberá crear fixtures en `tests/fixtures/` o definirlos inline.

**Mock Response: Order Book**
```json
{
  "hash": "0x...",
  "token_id": "123",
  "bids": [
    { "price": "0.48", "size": "1000" }
  ],
  "asks": [
    { "price": "0.52", "size": "500" }
  ]
}
```

**Mock Response: Order Created**
```json
{
  "order_id": "0x88888888",
  "status": "live",
  "transactions": []
}
```

## 5. Implementación en Rust (Skeleton)

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::{MockServer, Mock, ResponseTemplate};
    use wiremock::matchers::{method, path};

    // Helper para configurar el cliente apuntando al MockServer
    async fn setup_mock_client(server_uri: &str) -> PolymarketClient {
        unsafe { env::set_var("POLYMARKET_PRIVATE_KEY", "0x0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"); }
        let mut client = PolymarketClient::new().unwrap();
        client.clob_host = server_uri.to_string(); // Hack: Permitir inyectar host de test
        client
    }

    #[tokio::test]
    async fn test_get_market_price_success() {
        let mock_server = MockServer::start().await;
        
        Mock::given(method("GET"))
            .and(path("/book"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "bids": [{"price": "0.4", "size": "10"}],
                "asks": [{"price": "0.6", "size": "10"}]
            })))
            .mount(&mock_server)
            .await;

        let client = setup_mock_client(&mock_server.uri()).await;
        let price = client.get_market_price("dummy_token").await.unwrap();
        
        assert_eq!(price, 0.5);
    }
}
```

## 6. Siguientes Pasos
1.  Añadir `wiremock` y `serial_test` a `[dev-dependencies]` en `Cargo.toml`.
2.  Refactorizar `PolymarketClient` para permitir inyectar la `base_url` (actualmente hardcodeada) o hacerlo accesible para tests.
3.  Implementar los casos de prueba descritos.
