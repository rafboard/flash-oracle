# Especificación Técnica: Cliente High-Performance Polymarket (CLOB)

**Fecha:** 09 de Febrero de 2026
**Proyecto:** Flash Oracle Bot (Rust Core)
**Componente:** Execution Engine (`src/execution/polymarket.rs`)
**Prioridad:** Crítica (Ruta crítica de latencia)

## 1. Visión General
Este módulo implementará el cliente de conexión con **Polymarket**. A diferencia de un cliente web estándar, este componente está diseñado para **High Frequency Trading (HFT)**. Su único objetivo es minimizar el tiempo "Tick-to-Trade" (desde que el cerebro decide apostar hasta que la orden entra en el servidor de Polymarket).

El cliente interactuará con dos capas de Polymarket:
1.  **Gamma API (Data Layer):** Para indexar mercados y obtener IDs (Ruta lenta / Background).
2.  **CLOB API (Execution Layer):** Para leer el libro de órdenes y enviar transacciones (Ruta rápida / Hot Path).

## 2. Requisitos de Rendimiento (Non-Functional)
*   **Latencia de Red:** < 100ms (dependiendo de la ubicación del servidor).
*   **Overhead de Firma:** < 5ms (Signing local optimizado).
*   **Concurrencia:** Capacidad para mantener streams de precios via WebSocket sin bloquear el hilo de ejecución.

## 3. Arquitectura del Cliente

### 3.1 Stack Tecnológico
*   **HTTP Client:** `reqwest` con configuración optimizada para `Keep-Alive` y `TCP_NODELAY`.
*   **WebSockets:** `tokio-tungstenite` para suscripción a precios en tiempo real (CLOB Streaming).
*   **Criptografía:** `ethers-rs` para la firma EIP-712 (Typed Data Signing). Se debe evitar cualquier llamada RPC a la blockchain para firmar; la firma debe ser **100% offline/local**.

### 3.2 Estrategias de Optimización (HFT)

1.  **TCP Keep-Alive & Connection Pooling:**
    *   No realizar el handshake SSL/TLS en cada orden.
    *   Mantener un pool de conexiones calientes hacia `clob.polymarket.com`.
    *   Deshabilitar el algoritmo de Nagle (`TCP_NODELAY`).

2.  **Pre-computation (EIP-712):**
    *   Los dominios de firma EIP-712 (Domain Separator) no cambian. Deben calcularse *una vez* al inicio (en el `::new()`), no en cada trade.
    *   Solo se debe recalcular el hash del struct `Order`.

3.  **Ejecución Especulativa (Optional - Fase Avanzada):**
    *   Si la confianza del LLM es extrema (>95%), iniciar el proceso de firma *mientras* se termina de verificar el saldo, lanzando la petición HTTP en paralelo.

## 4. Definición de la API (Draft)

### Estructura Principal
```rust
pub struct PolymarketClient {
    http_client: reqwest::Client,
    signer: LocalWallet, // Private Key para firmar offline
    chain_id: u64,       // Polygon (137)
    clob_host: String,
    creds: ApiCredentials, // CLOB API Key/Secret/Passphrase
    // Cache de Domain Separator para EIP-712
    domain_separator: H256,
}
```

### Métodos Clave

#### `fn new(...) -> Self`
Inicializa el cliente, configura el pool HTTP y pre-calcula hashes criptográficos estáticos.

#### `async fn get_market_price(&self, token_id: &str) -> Result<f64>`
Consulta el "mid-price" o el "best ask" actual en el CLOB.
*   *Optimización:* Si es posible, leer de un cache local alimentado por WebSocket en lugar de hacer polling REST.

#### `async fn create_order(&self, order: OrderArgs) -> Result<String>`
El método crítico ("Kill Shot").
1.  Construye el payload EIP-712.
2.  Firma el payload localmente (CPU bound, muy rápido).
3.  Envía POST `/order` al CLOB API.
4.  Retorna el `orderID` o error inmediato.

**Headers requeridos en CLOB:**
*   `POLY-API-KEY`
*   `POLY-API-NONCE` (Timestamp)
*   `POLY-API-SIGNATURE` (Firma de autenticación de la request, distinta a la firma de la orden).

## 5. Modelo de Datos (EIP-712)
Polymarket usa el estándar Gnosis CTF. El desarrollador debe replicar exactamente la estructura de tipos para que el hash coincida con el contrato inteligente.

```rust
// Estructura simplificada para referencia EIP-712
struct Order {
    salt: u256,
    maker: Address,
    signer: Address,
    taker: Address,
    tokenId: u256,
    makerAmount: u256,
    takerAmount: u256,
    expiration: u256,
    nonce: u256,
    feeRateBps: u256,
    side: u8, // 0 = Buy, 1 = Sell
    signatureType: u8, 
}
```

## 6. Manejo de Errores y Métricas
El cliente debe ser "ruidoso" en caso de fallo para alertar a Grafana.

*   **Métricas a implementar:**
    *   `clob_signing_duration_seconds`: Tiempo dedicado a criptografía.
    *   `clob_request_duration_seconds`: Tiempo de red (RTT).
    *   `clob_orders_total`: Contador por estado (success/failed).

## 7. Configuración (.env)
Se requieren las siguientes variables nuevas:
```bash
POLYGON_PRIVATE_KEY=0x... (Wallet con USDC en Polygon)
POLY_API_KEY=...
POLY_API_SECRET=...
POLY_API_PASSPHRASE=...
POLY_PROXY_WALLET=0x... (Dirección del Proxy Contract del usuario)
```

## 8. Referencias
*   Polymarket CLOB API Docs: `https://docs.polymarket.com/`
*   Gnosis Safe EIP-712 Signatures.
