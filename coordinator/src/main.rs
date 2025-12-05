use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing::{info, error};

mod models;
mod queue;
mod provider;
mod state;
mod api;
mod solana;

use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("info,gpu_cluster_coordinator=debug")
        .init();

    // Load environment variables
    dotenv::dotenv().ok();

    info!("Starting GPU Cluster Coordinator");

    // Initialize database connection
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://localhost/gpu_cluster".to_string());
    let db_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&db_pool).await?;

    // Initialize Redis connection for queue management
    let redis_url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://localhost".to_string());
    let redis_client = redis::Client::open(redis_url)?;
    let redis_conn = redis_client.get_multiplexed_tokio_connection().await?;

    // Initialize Solana client
    let rpc_url = std::env::var("SOLANA_RPC_URL")
        .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string());
    let solana_client = solana_client::rpc_client::RpcClient::new(rpc_url);

    // Create application state
    let state = Arc::new(AppState::new(
        db_pool,
        redis_conn,
        solana_client,
    ));

    // Start background tasks
    tokio::spawn(background_tasks(state.clone()));

    // Build router
    let app = Router::new()
        // Health check
        .route("/health", get(health_check))
        
        // User API
        .route("/api/v1/jobs", post(api::submit_job))
        .route("/api/v1/jobs/:job_id", get(api::get_job_status))
        .route("/api/v1/jobs/:job_id/cancel", post(api::cancel_job))
        
        // Provider API
        .route("/api/v1/provider/register", post(api::register_provider))
        .route("/api/v1/provider/jobs/next", get(api::pull_next_job))
        .route("/api/v1/provider/jobs/:job_id/result", post(api::submit_result))
        .route("/api/v1/provider/heartbeat", post(api::provider_heartbeat))
        
        // Metrics and monitoring
        .route("/api/v1/metrics", get(api::get_metrics))
        .route("/api/v1/providers", get(api::list_providers))
        
        .layer(CorsLayer::permissive())
        .with_state(state);

    // Start server
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()?;
    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
    
    info!("Coordinator listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "gpu-cluster-coordinator",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn background_tasks(state: Arc<AppState>) {
    let state_clone = state.clone();
    
    // Task 1: Check for job timeouts every 30 seconds
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(30));
        loop {
            interval.tick().await;
            if let Err(e) = state_clone.check_timeouts().await {
                error!("Error checking timeouts: {:?}", e);
            }
        }
    });

    // Task 2: Monitor provider heartbeats every minute
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60));
        loop {
            interval.tick().await;
            if let Err(e) = state.check_provider_health().await {
                error!("Error checking provider health: {:?}", e);
            }
        }
    });
}

