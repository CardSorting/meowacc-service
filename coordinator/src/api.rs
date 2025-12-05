use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::models::*;
use crate::state::AppState;

pub async fn submit_job(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SubmitJobRequest>,
) -> Result<Json<SubmitJobResponse>, (StatusCode, String)> {
    // TODO: Extract user_id from authentication
    let user_id = "anonymous".to_string();

    let job = state
        .create_job(req, user_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // TODO: Calculate actual queue position
    let queue_position = 1;
    let estimated_wait_time_secs = 60;
    let estimated_cost = 0.02;

    Ok(Json(SubmitJobResponse {
        job_id: job.id,
        queue_position,
        estimated_wait_time_secs,
        estimated_cost,
    }))
}

pub async fn get_job_status(
    State(state): State<Arc<AppState>>,
    Path(job_id): Path<Uuid>,
) -> Result<Json<JobStatusResponse>, (StatusCode, String)> {
    let job = state
        .get_job(job_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Job not found".to_string()))?;

    Ok(Json(JobStatusResponse {
        job_id: job.id,
        status: job.status,
        provider_id: job.provider_id,
        progress: None, // TODO: Calculate progress
        result: job.result,
        error: job.error,
    }))
}

pub async fn cancel_job(
    State(state): State<Arc<AppState>>,
    Path(job_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let job = state
        .get_job(job_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Job not found".to_string()))?;

    // Only allow cancellation if not yet assigned
    if job.provider_id.is_some() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Cannot cancel job after assignment".to_string(),
        ));
    }

    state
        .update_job_status(job_id, JobStatus::Cancelled)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "status": "cancelled",
        "job_id": job_id
    })))
}

pub async fn register_provider(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterProviderRequest>,
) -> Result<Json<Provider>, (StatusCode, String)> {
    let provider = state
        .register_provider(req)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(provider))
}

pub async fn pull_next_job(
    State(state): State<Arc<AppState>>,
    Query(req): Query<PullJobRequest>,
) -> Result<Json<PullJobResponse>, (StatusCode, String)> {
    let job = state
        .pull_next_job(req.provider_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let wait_time_secs = if job.is_some() { 1 } else { 15 };

    Ok(Json(PullJobResponse {
        job,
        wait_time_secs,
    }))
}

pub async fn submit_result(
    State(state): State<Arc<AppState>>,
    Path(job_id): Path<Uuid>,
    Json(req): Json<SubmitResultRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let job = state
        .get_job(job_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Job not found".to_string()))?;

    // Verify provider owns this job
    if job.provider_id != Some(req.provider_id) {
        return Err((StatusCode::FORBIDDEN, "Unauthorized".to_string()));
    }

    // Update job with result
    sqlx::query!(
        "UPDATE jobs SET result = $1, status = $2, completed_at = $3 WHERE id = $4",
        req.result,
        JobStatus::Completed as JobStatus,
        chrono::Utc::now(),
        job_id
    )
    .execute(&state.db)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // TODO: Trigger payment release through Solana

    Ok(Json(serde_json::json!({
        "status": "completed",
        "job_id": job_id
    })))
}

pub async fn provider_heartbeat(
    State(state): State<Arc<AppState>>,
    Json(req): Json<HeartbeatRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    state
        .update_heartbeat(req.provider_id, req.current_jobs)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "status": "ok"
    })))
}

pub async fn get_metrics(
    State(state): State<Arc<AppState>>,
) -> Result<Json<CoordinationMetrics>, (StatusCode, String)> {
    // TODO: Calculate actual metrics
    let metrics = CoordinationMetrics {
        queue_depth: QueueDepth {
            priority: 0,
            standard: 0,
            batch: 0,
            total: 0,
        },
        active_providers: state.providers.len() as u64,
        total_providers: state.providers.len() as u64,
        provider_utilization: 0.0,
        jobs_per_second: 0.0,
        success_rate: 1.0,
    };

    Ok(Json(metrics))
}

pub async fn list_providers(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Provider>>, (StatusCode, String)> {
    let providers: Vec<Provider> = state
        .providers
        .iter()
        .map(|entry| entry.value().clone())
        .collect();

    Ok(Json(providers))
}

