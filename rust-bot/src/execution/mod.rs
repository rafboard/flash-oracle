pub mod polymarket;

use crate::TradeSignal;
use anyhow::Result;
pub use polymarket::{OrderArgs, OrderKind, OrderSide, PolymarketClient};

pub struct ExecutionService {
    polymarket_client: Option<PolymarketClient>,
}

impl ExecutionService {
    pub fn new() -> Self {
        Self {
            polymarket_client: None,
        }
    }

    /// Initialize with a live Polymarket client
    pub fn with_polymarket(client: PolymarketClient) -> Self {
        Self {
            polymarket_client: Some(client),
        }
    }

    pub async fn execute(&self, signal: &TradeSignal) -> Result<String> {
        tracing::info!("EXECUTION: Placing order for Market: {}", signal.market_id);
        tracing::info!(
            "EXECUTION: Direction: {:?} | Limit: ${} | Size: ${}",
            signal.direction,
            signal.price_limit,
            signal.size_usdc
        );

        // Use Polymarket client if available
        if let Some(client) = &self.polymarket_client {
            let order_args = OrderArgs {
                token_id: signal.market_id.clone(),
                side: match signal.direction {
                    crate::TradeDirection::BuyYes => OrderSide::Buy,
                    crate::TradeDirection::BuyNo => OrderSide::Sell,
                },
                amount: signal.size_usdc,
                price: Some(signal.price_limit),
                order_type: OrderKind::Limit,
            };

            return client.create_order(order_args).await;
        }

        // Fallback: Simulate if no client configured
        tracing::warn!("EXECUTION: No Polymarket client configured, simulating order");
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        Ok("0x_simulated_order_id".to_string())
    }
}
