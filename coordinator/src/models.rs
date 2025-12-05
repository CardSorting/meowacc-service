use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Job {
    pub id: Uuid,
    pub user_id: String,
    pub queue_type: QueueType,
    pub model: String,
    pub parameters: serde_json::Value,
    pub escrow_tx: String,
    pub escrow_amount: i64, // in lamports
    pub status: JobStatus,
    pub created_at: DateTime<Utc>,
    pub assigned_at: Option<DateTime<Utc>>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub provider_id: Option<Uuid>,
    pub retry_count: i32,
    pub max_retries: i32,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[sqlx(type_name = "queue_type", rename_all = "lowercase")]
pub enum QueueType {
    Priority,
    Standard,
    Batch,
}

impl QueueType {
    pub fn cost_multiplier(&self) -> f64 {
        match self {
            QueueType::Priority => 2.0,
            QueueType::Standard => 1.0,
            QueueType::Batch => 0.5,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[sqlx(type_name = "job_status", rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Assigned,
    Running,
    Completed,
    Failed,
    Cancelled,
    Timeout,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Provider {
    pub id: Uuid,
    pub wallet_address: String,
    pub gpu_type: String,
    pub gpu_memory_gb: i32,
    pub supported_models: Vec<String>,
    pub max_concurrent_jobs: i32,
    pub current_jobs: i32,
    pub base_rate: i64, // SOL per compute unit in lamports
    pub reputation_score: i32,
    pub total_jobs: i64,
    pub successful_jobs: i64,
    pub failed_jobs: i64,
    pub slash_count: i32,
    pub status: ProviderStatus,
    pub last_heartbeat: DateTime<Utc>,
    pub registered_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[sqlx(type_name = "provider_status", rename_all = "lowercase")]
pub enum ProviderStatus {
    Online,
    Offline,
    Busy,
    Suspended,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubmitJobRequest {
    pub model: String,
    pub parameters: serde_json::Value,
    pub queue_type: QueueType,
    pub escrow_tx: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubmitJobResponse {
    pub job_id: Uuid,
    pub queue_position: u32,
    pub estimated_wait_time_secs: u64,
    pub estimated_cost: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JobStatusResponse {
    pub job_id: Uuid,
    pub status: JobStatus,
    pub provider_id: Option<Uuid>,
    pub progress: Option<f64>,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RegisterProviderRequest {
    pub wallet_address: String,
    pub gpu_type: String,
    pub gpu_memory_gb: i32,
    pub supported_models: Vec<String>,
    pub max_concurrent_jobs: i32,
    pub base_rate: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PullJobRequest {
    pub provider_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PullJobResponse {
    pub job: Option<Job>,
    pub wait_time_secs: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubmitResultRequest {
    pub provider_id: Uuid,
    pub result: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HeartbeatRequest {
    pub provider_id: Uuid,
    pub current_jobs: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CoordinationMetrics {
    pub queue_depth: QueueDepth,
    pub active_providers: u64,
    pub total_providers: u64,
    pub provider_utilization: f64,
    pub jobs_per_second: f64,
    pub success_rate: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QueueDepth {
    pub priority: u64,
    pub standard: u64,
    pub batch: u64,
    pub total: u64,
}

