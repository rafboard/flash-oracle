//! High-performance Polymarket CLOB client with metrics instrumentation.

use anyhow::{Context, Result};
use polymarket_client_sdk::auth::{LocalSigner, Signer};
use polymarket_client_sdk::clob::types::request::OrderBookSummaryRequest;
use polymarket_client_sdk::clob::types::{Amount, OrderType, Side};
use polymarket_client_sdk::clob::{Client, Config};
use polymarket_client_sdk::types::Decimal;
use polymarket_client_sdk::POLYGON;
use std::env;
use std::str::FromStr;
use std::time::Instant;

// Type alias for the concrete signer type used by alloy
type PrivateKeySigner = LocalSigner<ethers::core::k256::ecdsa::SigningKey>;

/// Arguments for creating a new order on Polymarket
#[derive(Debug, Clone)]
pub struct OrderArgs {
    /// The token ID representing the market outcome
    pub token_id: String,
    /// Order side: Buy or Sell
    pub side: OrderSide,
    /// Amount in USDC (for market orders) or size in shares (for limit orders)
    pub amount: f64,
    /// Price limit (0.0-1.0) - only used for limit orders
    pub price: Option<f64>,
    /// Order type (Market/Limit)
    pub order_type: OrderKind,
}

#[derive(Debug, Clone, Copy)]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy)]
pub enum OrderKind {
    Market,
    Limit,
}

/// High-performance Polymarket CLOB client with metrics instrumentation.
///
/// This client wraps the official Polymarket SDK and adds metrics for:
/// - `clob_request_duration_seconds` - HTTP request latency
/// - `clob_signing_duration_seconds` - EIP-712 signing latency  
/// - `clob_orders_total` - Order counter by side/type/status
#[derive(Debug)]
pub struct PolymarketClient {
    signer: PrivateKeySigner,
    clob_host: String,
}

impl PolymarketClient {
    /// Creates a new PolymarketClient from environment variables.
    ///
    /// Required env vars:
    /// - `POLYMARKET_PRIVATE_KEY`: Hex-encoded private key (with 0x prefix)
    pub fn new() -> Result<Self> {
        let private_key =
            env::var("POLYMARKET_PRIVATE_KEY").context("POLYMARKET_PRIVATE_KEY must be set")?;

        let signer = PrivateKeySigner::from_str(&private_key)
            .context("Invalid private key format")?
            .with_chain_id(Some(POLYGON));

        tracing::info!(
            "Initialized PolymarketClient for address: {:?}",
            signer.address()
        );

        Ok(Self {
            signer,
            clob_host: "https://clob.polymarket.com".to_string(),
        })
    }

    /// Sets a custom CLOB host URL.
    ///
    /// Used primarily for testing with mock servers.
    #[cfg(test)]
    pub fn with_host(mut self, host: impl Into<String>) -> Self {
        self.clob_host = host.into();
        self
    }

    /// Gets the current mid-price for a market token.
    ///
    /// Returns a price between 0.0 and 1.0 representing the probability.
    pub async fn get_market_price(&self, token_id: &str) -> Result<f64> {
        let start = Instant::now();

        let client = Client::new(&self.clob_host, Config::default())
            .context("Failed to create CLOB client")?;

        // token_id is passed as String directly - SDK expects Into<String>
        let request = OrderBookSummaryRequest::builder()
            .token_id(token_id.to_string())
            .build();

        let book = client
            .order_book(&request)
            .await
            .context("Failed to fetch order book")?;

        let duration = start.elapsed().as_secs_f64();
        metrics::histogram!(
            "clob_request_duration_seconds",
            duration,
            "method" => "get_market_price"
        );

        // Calculate mid-price from best bid/ask
        let best_bid = book
            .bids
            .first()
            .map(|b| b.price.to_string().parse::<f64>().unwrap_or(0.0))
            .unwrap_or(0.0);
        let best_ask = book
            .asks
            .first()
            .map(|a| a.price.to_string().parse::<f64>().unwrap_or(1.0))
            .unwrap_or(1.0);

        let mid_price = (best_bid + best_ask) / 2.0;

        tracing::debug!(
            "Market {} price: bid={:.4} ask={:.4} mid={:.4}",
            token_id,
            best_bid,
            best_ask,
            mid_price
        );

        Ok(mid_price)
    }

    /// Creates and submits a new order to the CLOB.
    ///
    /// Returns the order ID on success.
    pub async fn create_order(&self, args: OrderArgs) -> Result<String> {
        let sign_start = Instant::now();

        // Authenticate for order placement
        let client = Client::new(&self.clob_host, Config::default())
            .context("Failed to create CLOB client")?
            .authentication_builder(&self.signer)
            .authenticate()
            .await
            .context("Failed to authenticate with Polymarket CLOB")?;

        let side = match args.side {
            OrderSide::Buy => Side::Buy,
            OrderSide::Sell => Side::Sell,
        };

        // Build the order based on type
        let signed_order = match args.order_type {
            OrderKind::Market => {
                let amount_decimal =
                    Decimal::from_str(&format!("{:.2}", args.amount)).context("Invalid amount")?;
                let order = client
                    .market_order()
                    .token_id(&args.token_id)
                    .amount(Amount::usdc(amount_decimal)?)
                    .side(side)
                    .order_type(OrderType::FOK)
                    .build()
                    .await
                    .context("Failed to build market order")?;

                client
                    .sign(&self.signer, order)
                    .await
                    .context("Failed to sign market order")?
            }
            OrderKind::Limit => {
                let price = args.price.unwrap_or(0.5);
                let price_decimal =
                    Decimal::from_str(&format!("{:.4}", price)).context("Invalid price")?;
                let size_decimal =
                    Decimal::from_str(&format!("{:.2}", args.amount)).context("Invalid size")?;

                let order = client
                    .limit_order()
                    .token_id(&args.token_id)
                    .size(size_decimal)
                    .price(price_decimal)
                    .side(side)
                    .build()
                    .await
                    .context("Failed to build limit order")?;

                client
                    .sign(&self.signer, order)
                    .await
                    .context("Failed to sign limit order")?
            }
        };

        let sign_duration = sign_start.elapsed().as_secs_f64();
        metrics::histogram!("clob_signing_duration_seconds", sign_duration);

        // Submit order
        let request_start = Instant::now();
        let response = client
            .post_order(signed_order)
            .await
            .context("Failed to submit order")?;

        let request_duration = request_start.elapsed().as_secs_f64();
        metrics::histogram!(
            "clob_request_duration_seconds",
            request_duration,
            "method" => "create_order"
        );

        // Record order metrics
        metrics::counter!(
            "clob_orders_total",
            1,
            "side" => format!("{:?}", args.side),
            "type" => format!("{:?}", args.order_type),
            "status" => "success"
        );

        // response.order_id is already a String in the SDK
        let order_id = response.order_id;

        tracing::info!(
            "Order submitted: id={} side={:?} amount={} sign_time={:.3}ms request_time={:.3}ms",
            order_id,
            args.side,
            args.amount,
            sign_duration * 1000.0,
            request_duration * 1000.0
        );

        Ok(order_id)
    }
}

#[cfg(test)]
#[path = "polymarket_tests.rs"]
mod tests;
