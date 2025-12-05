use crate::models::*;
use anyhow::Result;
use chrono::Utc;
use dashmap::DashMap;
use redis::AsyncCommands;
use solana_client::rpc_client::RpcClient;
use sqlx::PgPool;
use std::sync::Arc;
use tracing::{info, warn};
use uuid::Uuid;

pub struct AppState {
    pub db: PgPool,
    pub redis: Arc<tokio::sync::Mutex<redis::aio::MultiplexedConnection>>,
    pub solana: Arc<RpcClient>,
    pub jobs: Arc<DashMap<Uuid, Job>>,
    pub providers: Arc<DashMap<Uuid, Provider>>,
}

impl AppState {
    pub fn new(
        db: PgPool,
        redis: redis::aio::MultiplexedConnection,
        solana: RpcClient,
    ) -> Self {
        Self {
            db,
            redis: Arc::new(tokio::sync::Mutex::new(redis)),
            solana: Arc::new(solana),
            jobs: Arc::new(DashMap::new()),
            providers: Arc::new(DashMap::new()),
        }
    }

    // Job operations

    pub async fn create_job(&self, req: SubmitJobRequest, user_id: String) -> Result<Job> {
        let job_id = Uuid::new_v4();
        let now = Utc::now();

        let job = Job {
            id: job_id,
            user_id,
            queue_type: req.queue_type,
            model: req.model,
            parameters: req.parameters,
            escrow_tx: req.escrow_tx,
            escrow_amount: 0, // Will be fetched from blockchain
            status: JobStatus::Queued,
            created_at: now,
            assigned_at: None,
            started_at: None,
            completed_at: None,
            provider_id: None,
            retry_count: 0,
            max_retries: 3,
            result: None,
            error: None,
        };

        // Store in database
        sqlx::query!(
            r#"
            INSERT INTO jobs (
                id, user_id, queue_type, model, parameters, escrow_tx, 
                escrow_amount, status, created_at, max_retries
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
            job.id,
            job.user_id,
            job.queue_type as QueueType,
            job.model,
            job.parameters,
            job.escrow_tx,
            job.escrow_amount,
            job.status as JobStatus,
            job.created_at,
            job.max_retries
        )
        .execute(&self.db)
        .await?;

        // Add to queue in Redis
        let queue_key = format!("queue:{}", queue_type_to_string(req.queue_type));
        let mut redis = self.redis.lock().await;
        redis.rpush::<_, _, ()>(&queue_key, job_id.to_string()).await?;
        drop(redis);

        // Cache in memory
        self.jobs.insert(job_id, job.clone());

        info!("Job created: {}", job_id);
        Ok(job)
    }

    pub async fn get_job(&self, job_id: Uuid) -> Result<Option<Job>> {
        // Check memory cache first
        if let Some(job) = self.jobs.get(&job_id) {
            return Ok(Some(job.clone()));
        }

        // Fetch from database
        let job = sqlx::query_as!(
            Job,
            r#"
            SELECT 
                id, user_id, 
                queue_type as "queue_type: QueueType", 
                model, parameters, escrow_tx, escrow_amount,
                status as "status: JobStatus",
                created_at, assigned_at, started_at, completed_at,
                provider_id, retry_count, max_retries, result, error
            FROM jobs WHERE id = $1
            "#,
            job_id
        )
        .fetch_optional(&self.db)
        .await?;

        if let Some(ref j) = job {
            self.jobs.insert(job_id, j.clone());
        }

        Ok(job)
    }

    pub async fn update_job_status(&self, job_id: Uuid, status: JobStatus) -> Result<()> {
        let now = Utc::now();

        // Update in database
        sqlx::query!(
            r#"
            UPDATE jobs 
            SET status = $1,
                assigned_at = CASE WHEN $1 = 'assigned' THEN $2 ELSE assigned_at END,
                started_at = CASE WHEN $1 = 'running' THEN $2 ELSE started_at END,
                completed_at = CASE WHEN $1 IN ('completed', 'failed', 'cancelled', 'timeout') 
                                   THEN $2 ELSE completed_at END
            WHERE id = $3
            "#,
            status as JobStatus,
            now,
            job_id
        )
        .execute(&self.db)
        .await?;

        // Update in cache
        if let Some(mut job) = self.jobs.get_mut(&job_id) {
            job.status = status;
            match status {
                JobStatus::Assigned => job.assigned_at = Some(now),
                JobStatus::Running => job.started_at = Some(now),
                JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled | JobStatus::Timeout => {
                    job.completed_at = Some(now);
                }
                _ => {}
            }
        }

        Ok(())
    }

    pub async fn assign_job_to_provider(&self, job_id: Uuid, provider_id: Uuid) -> Result<()> {
        sqlx::query!(
            "UPDATE jobs SET provider_id = $1, status = $2, assigned_at = $3 WHERE id = $4",
            provider_id,
            JobStatus::Assigned as JobStatus,
            Utc::now(),
            job_id
        )
        .execute(&self.db)
        .await?;

        if let Some(mut job) = self.jobs.get_mut(&job_id) {
            job.provider_id = Some(provider_id);
            job.status = JobStatus::Assigned;
            job.assigned_at = Some(Utc::now());
        }

        Ok(())
    }

    // Provider operations

    pub async fn register_provider(&self, req: RegisterProviderRequest) -> Result<Provider> {
        let provider_id = Uuid::new_v4();
        let now = Utc::now();

        let provider = Provider {
            id: provider_id,
            wallet_address: req.wallet_address,
            gpu_type: req.gpu_type,
            gpu_memory_gb: req.gpu_memory_gb,
            supported_models: req.supported_models,
            max_concurrent_jobs: req.max_concurrent_jobs,
            current_jobs: 0,
            base_rate: req.base_rate,
            reputation_score: 100,
            total_jobs: 0,
            successful_jobs: 0,
            failed_jobs: 0,
            slash_count: 0,
            status: ProviderStatus::Online,
            last_heartbeat: now,
            registered_at: now,
        };

        // Store in database
        sqlx::query!(
            r#"
            INSERT INTO providers (
                id, wallet_address, gpu_type, gpu_memory_gb, supported_models,
                max_concurrent_jobs, current_jobs, base_rate, reputation_score,
                total_jobs, successful_jobs, failed_jobs, slash_count, status,
                last_heartbeat, registered_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            "#,
            provider.id,
            provider.wallet_address,
            provider.gpu_type,
            provider.gpu_memory_gb,
            &provider.supported_models,
            provider.max_concurrent_jobs,
            provider.current_jobs,
            provider.base_rate,
            provider.reputation_score,
            provider.total_jobs,
            provider.successful_jobs,
            provider.failed_jobs,
            provider.slash_count,
            provider.status as ProviderStatus,
            provider.last_heartbeat,
            provider.registered_at
        )
        .execute(&self.db)
        .await?;

        // Cache in memory
        self.providers.insert(provider_id, provider.clone());

        info!("Provider registered: {}", provider_id);
        Ok(provider)
    }

    pub async fn get_provider(&self, provider_id: Uuid) -> Result<Option<Provider>> {
        // Check memory cache first
        if let Some(provider) = self.providers.get(&provider_id) {
            return Ok(Some(provider.clone()));
        }

        // Fetch from database
        let provider = sqlx::query_as!(
            Provider,
            r#"
            SELECT 
                id, wallet_address, gpu_type, gpu_memory_gb, supported_models,
                max_concurrent_jobs, current_jobs, base_rate, reputation_score,
                total_jobs, successful_jobs, failed_jobs, slash_count,
                status as "status: ProviderStatus",
                last_heartbeat, registered_at
            FROM providers WHERE id = $1
            "#,
            provider_id
        )
        .fetch_optional(&self.db)
        .await?;

        if let Some(ref p) = provider {
            self.providers.insert(provider_id, p.clone());
        }

        Ok(provider)
    }

    pub async fn update_heartbeat(&self, provider_id: Uuid, current_jobs: i32) -> Result<()> {
        let now = Utc::now();

        sqlx::query!(
            "UPDATE providers SET last_heartbeat = $1, current_jobs = $2, status = $3 WHERE id = $4",
            now,
            current_jobs,
            ProviderStatus::Online as ProviderStatus,
            provider_id
        )
        .execute(&self.db)
        .await?;

        if let Some(mut provider) = self.providers.get_mut(&provider_id) {
            provider.last_heartbeat = now;
            provider.current_jobs = current_jobs;
            provider.status = ProviderStatus::Online;
        }

        Ok(())
    }

    pub async fn pull_next_job(&self, provider_id: Uuid) -> Result<Option<Job>> {
        let provider = self.get_provider(provider_id).await?
            .ok_or_else(|| anyhow::anyhow!("Provider not found"))?;

        // Check if provider has capacity
        if provider.current_jobs >= provider.max_concurrent_jobs {
            return Ok(None);
        }

        // Try queues in priority order
        let queue_order = ["queue:priority", "queue:standard", "queue:batch"];

        let mut redis = self.redis.lock().await;
        for queue_key in queue_order {
            // Pop job from queue
            if let Ok(Some(job_id_str)) = redis.lpop::<_, Option<String>>(queue_key, None).await {
                if let Ok(job_id) = Uuid::parse_str(&job_id_str) {
                    if let Some(job) = self.get_job(job_id).await? {
                        // Check if provider supports this model
                        if provider.supported_models.contains(&job.model) {
                            // Assign job to provider
                            drop(redis);
                            self.assign_job_to_provider(job_id, provider_id).await?;
                            return self.get_job(job_id).await;
                        } else {
                            // Put job back in queue
                            let _ = redis.rpush::<_, _, ()>(queue_key, job_id_str).await;
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    // Background tasks

    pub async fn check_timeouts(&self) -> Result<()> {
        let now = Utc::now();
        let timeout_threshold = now - chrono::Duration::seconds(300); // 5 minutes

        let jobs = sqlx::query_as!(
            Job,
            r#"
            SELECT 
                id, user_id, 
                queue_type as "queue_type: QueueType", 
                model, parameters, escrow_tx, escrow_amount,
                status as "status: JobStatus",
                created_at, assigned_at, started_at, completed_at,
                provider_id, retry_count, max_retries, result, error
            FROM jobs 
            WHERE status IN ('running', 'assigned') 
            AND started_at < $1
            "#,
            timeout_threshold
        )
        .fetch_all(&self.db)
        .await?;

        for job in jobs {
            warn!("Job {} timed out", job.id);
            
            if job.retry_count < job.max_retries {
                // Requeue job
                self.requeue_job(job.id).await?;
            } else {
                // Mark as failed and refund
                self.update_job_status(job.id, JobStatus::Timeout).await?;
                // TODO: Trigger refund through Solana
            }
        }

        Ok(())
    }

    pub async fn check_provider_health(&self) -> Result<()> {
        let now = Utc::now();
        let offline_threshold = now - chrono::Duration::seconds(120); // 2 minutes

        let offline_providers = sqlx::query_as!(
            Provider,
            r#"
            SELECT 
                id, wallet_address, gpu_type, gpu_memory_gb, supported_models,
                max_concurrent_jobs, current_jobs, base_rate, reputation_score,
                total_jobs, successful_jobs, failed_jobs, slash_count,
                status as "status: ProviderStatus",
                last_heartbeat, registered_at
            FROM providers 
            WHERE last_heartbeat < $1 AND status = 'online'
            "#,
            offline_threshold
        )
        .fetch_all(&self.db)
        .await?;

        for provider in offline_providers {
            warn!("Provider {} went offline", provider.id);
            sqlx::query!(
                "UPDATE providers SET status = $1 WHERE id = $2",
                ProviderStatus::Offline as ProviderStatus,
                provider.id
            )
            .execute(&self.db)
            .await?;
        }

        Ok(())
    }

    async fn requeue_job(&self, job_id: Uuid) -> Result<()> {
        if let Some(mut job) = self.jobs.get_mut(&job_id) {
            job.retry_count += 1;
            job.status = JobStatus::Queued;
            job.provider_id = None;
            job.assigned_at = None;
            job.started_at = None;
        }

        sqlx::query!(
            r#"
            UPDATE jobs 
            SET retry_count = retry_count + 1,
                status = 'queued',
                provider_id = NULL,
                assigned_at = NULL,
                started_at = NULL
            WHERE id = $1
            "#,
            job_id
        )
        .execute(&self.db)
        .await?;

        // Add back to queue
        if let Some(job) = self.get_job(job_id).await? {
            let queue_key = format!("queue:{}", queue_type_to_string(job.queue_type));
            let mut redis = self.redis.lock().await;
            redis.rpush::<_, _, ()>(&queue_key, job_id.to_string()).await?;
        }

        Ok(())
    }
}

fn queue_type_to_string(queue_type: QueueType) -> &'static str {
    match queue_type {
        QueueType::Priority => "priority",
        QueueType::Standard => "standard",
        QueueType::Batch => "batch",
    }
}

