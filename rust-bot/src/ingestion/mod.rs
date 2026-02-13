pub mod normalizer;
pub mod telegram;

use crate::core::Stimulus;
use anyhow::Result;
use async_trait::async_trait;
use tokio::sync::mpsc::Sender;

#[async_trait]
pub trait Ingestor {
    async fn run(&self, tx: Sender<Stimulus>) -> Result<()>;
}
