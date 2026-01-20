mod models;
mod layout;
mod tables;
mod chunker;
mod ocr;
mod storage;
mod extraction;

use tracing::{info, error};
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    info!("DataForge Rust Worker starting up...");

    // TODO: Connect to Redis (Asynq)
    // TODO: Connect to MinIO
    // TODO: Start processing loop

    info!("Worker initialized. Waiting for jobs...");

    Ok(())
}
