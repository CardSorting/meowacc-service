# Task, Queue, and Job Coordination Layer

**Date**: 2025-12-03  
**Purpose**: Define the coordination architecture for distributing, queuing, and executing jobs across the decentralized compute cluster.

---

## Executive Summary

This document outlines the **coordination layer architecture** that manages task distribution, job queuing, and work execution across provider nodes in a decentralized, trustless manner.

**Core Philosophy**: Minimal coordination overhead, maximum provider autonomy, transparent job distribution.

---

## Architecture Overview

### Three-Tier Coordination Model

```
┌─────────────────────────────────────────────────────────────┐
│                    USER LAYER                                │
│  Submit jobs → Get results                                   │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────────────────────────┐
│               COORDINATION LAYER                             │
│                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │ Job Queue    │  │ Task Router  │  │ State Tracker│     │
│  │ Management   │  │ & Matcher    │  │ & Monitor    │     │
│  └──────────────┘  └──────────────┘  └──────────────┘     │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────────────────────────┐
│                PROVIDER LAYER                                │
│  Execute jobs → Return results                               │
└─────────────────────────────────────────────────────────────┘
```

---

## Layer 1: Job Queue Management

### Purpose

Manage incoming jobs, prioritize them, and ensure fair distribution across available providers.

### Queue Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Job Queue System                         │
│                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │ Priority     │  │ Standard     │  │ Batch        │     │
│  │ Queue        │  │ Queue        │  │ Queue        │     │
│  │ (Express)    │  │ (Normal)     │  │ (Economy)    │     │
│  │              │  │              │  │              │     │
│  │ - Pay 2x     │  │ - Standard   │  │ - Pay 0.5x   │     │
│  │ - < 30s wait │  │ - < 2m wait  │  │ - Best effort│     │
│  │ - High prior │  │ - Fair queue │  │ - Low cost   │     │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘     │
│         │                 │                  │              │
│         └─────────────────┼──────────────────┘              │
│                           │                                 │
│                           ▼                                 │
│              ┌──────────────────────────┐                   │
│              │  Unified Job Pool        │                   │
│              │                          │                   │
│              │  - Deduplication         │                   │
│              │  - Load Balancing        │                   │
│              │  - Fair Distribution     │                   │
│              └──────────────────────────┘                   │
└─────────────────────────────────────────────────────────────┘
```

### Queue Properties

#### Priority Queue (Express)
- **SLA**: < 30 seconds wait time
- **Cost**: 2x standard rate
- **Use Case**: Real-time applications, urgent requests
- **Limit**: Max 10% of total queue capacity

#### Standard Queue (Normal)
- **SLA**: < 2 minutes wait time
- **Cost**: Standard rate (1x)
- **Use Case**: Most user requests
- **Limit**: No limit

#### Batch Queue (Economy)
- **SLA**: Best effort (5-30 minutes)
- **Cost**: 0.5x standard rate
- **Use Case**: Bulk processing, non-urgent tasks
- **Limit**: Processed during off-peak times

### Job Properties

```rust
struct Job {
    id: String,              // Unique job identifier
    user_id: String,         // User who submitted the job
    queue_type: QueueType,   // Priority, Standard, or Batch
    model: String,           // Model to use (e.g., "stable-diffusion-v1-5")
    parameters: JobParams,   // Prompt, steps, dimensions, etc.
    escrow_tx: String,       // Solana escrow transaction signature
    escrow_amount: f64,      // SOL amount in escrow
    status: JobStatus,       // Queued, Assigned, Running, Completed, Failed
    created_at: DateTime,    // When job was submitted
    assigned_at: Option<DateTime>,  // When assigned to provider
    started_at: Option<DateTime>,   // When execution started
    completed_at: Option<DateTime>, // When execution completed
    provider_id: Option<String>,    // Assigned provider
    retry_count: u32,        // Number of retries
    max_retries: u32,        // Maximum retries (default: 3)
}

enum JobStatus {
    Queued,      // In queue, waiting for assignment
    Assigned,    // Assigned to provider, not started
    Running,     // Provider is executing
    Completed,   // Successfully completed
    Failed,      // Failed after max retries
    Cancelled,   // User cancelled
    Timeout,     // Exceeded max execution time
}
```

### Queue Operations

```rust
// Submit job to queue
async fn submit_job(job: Job) -> Result<JobId> {
    // 1. Validate job parameters
    validate_job(&job)?;
    
    // 2. Check escrow payment
    verify_escrow(&job.escrow_tx, &job.escrow_amount)?;
    
    // 3. Deduplicate if needed
    if let Some(existing) = check_duplicate(&job)? {
        return Ok(existing.id);
    }
    
    // 4. Add to appropriate queue
    let queue = match job.queue_type {
        QueueType::Priority => &mut priority_queue,
        QueueType::Standard => &mut standard_queue,
        QueueType::Batch => &mut batch_queue,
    };
    
    queue.push(job.clone()).await?;
    
    // 5. Notify matching providers
    notify_providers(&job).await?;
    
    Ok(job.id)
}

// Get next job from queue (provider perspective)
async fn get_next_job(provider_id: String, capabilities: ProviderCapabilities) 
    -> Option<Job> {
    // Priority order: Express → Standard → Batch
    
    // 1. Check priority queue first
    if let Some(job) = priority_queue.pop_matching(&capabilities).await {
        return Some(job);
    }
    
    // 2. Check standard queue
    if let Some(job) = standard_queue.pop_matching(&capabilities).await {
        return Some(job);
    }
    
    // 3. Check batch queue (only if provider opts in)
    if provider_preferences.accepts_batch {
        if let Some(job) = batch_queue.pop_matching(&capabilities).await {
            return Some(job);
        }
    }
    
    None
}
```

---

## Layer 2: Task Routing & Matching

### Purpose

Match jobs to the most suitable providers based on capabilities, performance, cost, and availability.

### Provider Registry

```rust
struct Provider {
    id: String,
    wallet_address: String,
    
    // Capabilities
    gpu_type: String,           // "A100", "4090", "V100", etc.
    gpu_memory: u64,            // GB
    supported_models: Vec<String>, // Models cached/available
    max_concurrent_jobs: u32,   // Parallel job capacity
    
    // Performance metrics
    average_time: HashMap<String, f64>, // Model → avg seconds
    success_rate: f64,          // 0.0 - 1.0
    total_jobs: u64,
    successful_jobs: u64,
    
    // Availability
    status: ProviderStatus,     // Online, Offline, Busy, Maintenance
    current_jobs: u32,          // Currently executing
    last_heartbeat: DateTime,   // Last ping timestamp
    
    // Economic
    base_rate: f64,             // SOL per compute unit
    discount_batch: f64,        // Discount for batch jobs
    
    // Reputation
    reputation_score: f64,      // 0.0 - 100.0
    slash_count: u32,           // Times penalized
}

enum ProviderStatus {
    Online,       // Available for jobs
    Offline,      // Not available
    Busy,         // At capacity
    Maintenance,  // Temporarily unavailable
}
```

### Matching Algorithm

```rust
async fn match_job_to_provider(job: &Job) -> Option<Provider> {
    // 1. Get eligible providers
    let mut eligible = get_eligible_providers(job).await;
    
    // Filter by model support
    eligible.retain(|p| p.supported_models.contains(&job.model));
    
    // Filter by availability
    eligible.retain(|p| {
        p.status == ProviderStatus::Online &&
        p.current_jobs < p.max_concurrent_jobs
    });
    
    // Filter by minimum reputation
    eligible.retain(|p| p.reputation_score > 70.0);
    
    if eligible.is_empty() {
        return None;
    }
    
    // 2. Score providers
    let mut scored: Vec<(Provider, f64)> = eligible.iter()
        .map(|p| (p.clone(), score_provider(p, job)))
        .collect();
    
    // 3. Sort by score (highest first)
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    
    // 4. Return best match
    scored.first().map(|(p, _)| p.clone())
}

fn score_provider(provider: &Provider, job: &Job) -> f64 {
    let mut score = 0.0;
    
    // Performance (40% weight)
    if let Some(avg_time) = provider.average_time.get(&job.model) {
        // Faster = better (inverse time)
        score += (1.0 / avg_time) * 40.0;
    }
    
    // Success rate (30% weight)
    score += provider.success_rate * 30.0;
    
    // Availability (20% weight)
    let capacity_ratio = 1.0 - (provider.current_jobs as f64 / 
                                provider.max_concurrent_jobs as f64);
    score += capacity_ratio * 20.0;
    
    // Reputation (10% weight)
    score += (provider.reputation_score / 100.0) * 10.0;
    
    // Bonus: Has model cached
    if provider.supported_models.contains(&job.model) {
        score += 5.0;
    }
    
    score
}
```

### Job Assignment Flow

```
┌─────────────────────────────────────────────────────────────┐
│  Job Assignment Flow                                        │
│                                                              │
│  1. Job enters queue                                        │
│     ↓                                                        │
│  2. Check if providers are available                        │
│     ↓                                                        │
│  3. Filter by capabilities (model, GPU, etc.)               │
│     ↓                                                        │
│  4. Score providers (performance, reputation, availability) │
│     ↓                                                        │
│  5. Assign to best-matching provider                        │
│     ↓                                                        │
│  6. Provider acknowledges assignment                        │
│     ↓                                                        │
│  7. Set job status to "Running"                             │
│     ↓                                                        │
│  8. Monitor execution (heartbeat checks)                    │
│     ↓                                                        │
│  9. Receive result or handle timeout                        │
│     ↓                                                        │
│  10. Release escrow payment or retry                        │
└─────────────────────────────────────────────────────────────┘
```

---

## Layer 3: State Tracking & Monitoring

### Purpose

Track job lifecycle, monitor provider health, and ensure reliability through timeout handling and automatic retries.

### State Machine

```
┌─────────────────────────────────────────────────────────────┐
│                    Job State Machine                        │
│                                                              │
│                     ┌─────────┐                             │
│                     │ Queued  │                             │
│                     └────┬────┘                             │
│                          │                                  │
│                          ▼                                  │
│                   ┌──────────────┐                          │
│                   │  Assigned    │                          │
│                   └──────┬───────┘                          │
│                          │                                  │
│                          ▼                                  │
│                   ┌──────────────┐                          │
│               ┌──→│   Running    │──┐                       │
│               │   └──────┬───────┘  │                       │
│               │          │          │                       │
│      Timeout  │          │          │ Heartbeat             │
│      Retry    │          ▼          │ Lost                  │
│               │   ┌──────────────┐  │                       │
│               └───│  Completed   │  │                       │
│                   └──────────────┘  │                       │
│                          │          │                       │
│                          │          ▼                       │
│                          │   ┌──────────────┐               │
│                          └──→│   Failed     │               │
│                              └──────────────┘               │
│                                                              │
│                              ┌──────────────┐               │
│                          ┌──→│  Cancelled   │               │
│                          │   └──────────────┘               │
│                          │                                  │
│                          │   ┌──────────────┐               │
│                          └──→│   Timeout    │               │
│                              └──────────────┘               │
└─────────────────────────────────────────────────────────────┘
```

### State Tracking System

```rust
struct StateTracker {
    jobs: Arc<DashMap<String, Job>>,
    providers: Arc<DashMap<String, Provider>>,
    metrics: Arc<SystemMetrics>,
}

impl StateTracker {
    // Update job state
    async fn update_job_state(&self, job_id: &str, new_state: JobStatus) 
        -> Result<()> {
        let mut job = self.jobs.get_mut(job_id)
            .ok_or(Error::JobNotFound)?;
        
        let old_state = job.status.clone();
        job.status = new_state.clone();
        
        // Update timestamps
        match new_state {
            JobStatus::Assigned => job.assigned_at = Some(Utc::now()),
            JobStatus::Running => job.started_at = Some(Utc::now()),
            JobStatus::Completed => job.completed_at = Some(Utc::now()),
            _ => {}
        }
        
        // Log state transition
        log::info!("Job {} transitioned from {:?} to {:?}", 
                   job_id, old_state, new_state);
        
        // Trigger actions based on state
        self.handle_state_transition(&job, old_state, new_state).await?;
        
        Ok(())
    }
    
    // Handle provider heartbeat
    async fn heartbeat(&self, provider_id: &str) -> Result<()> {
        let mut provider = self.providers.get_mut(provider_id)
            .ok_or(Error::ProviderNotFound)?;
        
        provider.last_heartbeat = Utc::now();
        
        // Update status if was offline
        if provider.status == ProviderStatus::Offline {
            provider.status = ProviderStatus::Online;
            log::info!("Provider {} came back online", provider_id);
        }
        
        Ok(())
    }
    
    // Check for stale jobs and timeout
    async fn check_timeouts(&self) -> Result<()> {
        let now = Utc::now();
        
        for mut entry in self.jobs.iter_mut() {
            let job = entry.value_mut();
            
            // Check if job is running but hasn't been updated
            if job.status == JobStatus::Running {
                if let Some(started_at) = job.started_at {
                    let elapsed = (now - started_at).num_seconds();
                    let timeout = self.get_timeout_for_job(job);
                    
                    if elapsed > timeout {
                        log::warn!("Job {} timed out after {}s", 
                                   job.id, elapsed);
                        self.handle_timeout(job).await?;
                    }
                }
            }
            
            // Check if provider is still alive
            if job.status == JobStatus::Running || job.status == JobStatus::Assigned {
                if let Some(provider_id) = &job.provider_id {
                    if let Some(provider) = self.providers.get(provider_id) {
                        let last_ping = (now - provider.last_heartbeat).num_seconds();
                        
                        if last_ping > 60 {
                            log::warn!("Provider {} unresponsive for {}s", 
                                       provider_id, last_ping);
                            self.reassign_job(job).await?;
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    // Handle job timeout
    async fn handle_timeout(&self, job: &mut Job) -> Result<()> {
        job.retry_count += 1;
        
        if job.retry_count >= job.max_retries {
            // Max retries exceeded, mark as failed
            job.status = JobStatus::Failed;
            
            // Refund escrow to user
            self.refund_escrow(job).await?;
            
            // Slash provider reputation
            if let Some(provider_id) = &job.provider_id {
                self.slash_provider(provider_id, SlashReason::Timeout).await?;
            }
        } else {
            // Retry job
            job.status = JobStatus::Queued;
            job.provider_id = None;
            job.assigned_at = None;
            job.started_at = None;
            
            log::info!("Retrying job {} (attempt {}/{})", 
                       job.id, job.retry_count, job.max_retries);
            
            // Re-queue job
            self.requeue_job(job).await?;
        }
        
        Ok(())
    }
}
```

### Monitoring & Metrics

```rust
struct SystemMetrics {
    // Queue metrics
    queue_depth: AtomicU64,           // Jobs in queue
    avg_queue_time: AtomicU64,        // Average wait time (ms)
    
    // Job metrics
    total_jobs: AtomicU64,
    successful_jobs: AtomicU64,
    failed_jobs: AtomicU64,
    avg_execution_time: HashMap<String, f64>, // Per model
    
    // Provider metrics
    active_providers: AtomicU64,
    total_capacity: AtomicU64,        // Total job slots
    utilized_capacity: AtomicU64,     // Used job slots
    
    // Economic metrics
    total_volume: AtomicU64,          // Total SOL processed
    total_fees: AtomicU64,            // Total fees collected
}

impl SystemMetrics {
    // Calculate queue utilization
    fn queue_utilization(&self) -> f64 {
        let depth = self.queue_depth.load(Ordering::Relaxed) as f64;
        let capacity = self.total_capacity.load(Ordering::Relaxed) as f64;
        
        if capacity == 0.0 {
            return 0.0;
        }
        
        depth / capacity
    }
    
    // Calculate provider utilization
    fn provider_utilization(&self) -> f64 {
        let used = self.utilized_capacity.load(Ordering::Relaxed) as f64;
        let total = self.total_capacity.load(Ordering::Relaxed) as f64;
        
        if total == 0.0 {
            return 0.0;
        }
        
        used / total
    }
    
    // Get success rate
    fn success_rate(&self) -> f64 {
        let total = self.total_jobs.load(Ordering::Relaxed) as f64;
        let successful = self.successful_jobs.load(Ordering::Relaxed) as f64;
        
        if total == 0.0 {
            return 1.0;
        }
        
        successful / total
    }
}
```

---

## Decentralized Coordination

### Challenge

Traditional job queues rely on centralized coordinators. We need a decentralized approach that maintains fairness and reliability.

### Hybrid Approach

```
┌─────────────────────────────────────────────────────────────┐
│           Hybrid Coordination Architecture                  │
│                                                              │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  On-Chain (Solana)                                    │  │
│  │  - Escrow holding                                     │  │
│  │  - Payment release                                    │  │
│  │  - Dispute resolution                                 │  │
│  │  - Provider registration                              │  │
│  │  - Reputation scores                                  │  │
│  └──────────────────────────────────────────────────────┘  │
│                          ▲                                   │
│                          │                                   │
│                          │  State anchoring                  │
│                          │  (periodic)                       │
│                          │                                   │
│  ┌──────────────────────┼───────────────────────────────┐  │
│  │  Off-Chain (Fast)    │                               │  │
│  │                      ▼                               │  │
│  │  - Job queuing                                        │  │
│  │  - Task routing                                       │  │
│  │  - Real-time matching                                 │  │
│  │  - Heartbeat monitoring                               │  │
│  │  - Result streaming                                   │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### Why Hybrid?

1. **Performance**: Off-chain coordination provides sub-second matching
2. **Cost**: Avoid gas fees for every coordination action
3. **Scalability**: Handle thousands of jobs per second
4. **Trust**: On-chain escrow ensures payment security
5. **Decentralization**: Provider registration and reputation on-chain

### State Anchoring

Periodically anchor coordination state to blockchain:

```rust
async fn anchor_state_to_chain(&self) -> Result<()> {
    // Collect state to anchor
    let state_root = self.compute_state_root().await?;
    
    let anchor = StateAnchor {
        timestamp: Utc::now(),
        jobs_processed: self.metrics.successful_jobs.load(Ordering::Relaxed),
        total_volume: self.metrics.total_volume.load(Ordering::Relaxed),
        active_providers: self.metrics.active_providers.load(Ordering::Relaxed),
        state_root,
    };
    
    // Submit to blockchain
    submit_anchor_transaction(&anchor).await?;
    
    log::info!("Anchored state to chain: {:?}", anchor);
    
    Ok(())
}
```

---

## Provider Pull Model

### Philosophy

Rather than pushing jobs to providers, let providers **pull jobs they want** based on their preferences and capabilities.

### Benefits

1. **Provider Autonomy**: Providers choose jobs that fit their capabilities
2. **No Central Authority**: No single coordinator controlling job distribution
3. **Load Balancing**: Natural load balancing through self-selection
4. **Flexibility**: Providers can specialize in specific models/tasks

### Implementation

```rust
// Provider pulls next job
async fn provider_pull_job(provider: &Provider) -> Option<Job> {
    // 1. Check provider capacity
    if provider.current_jobs >= provider.max_concurrent_jobs {
        return None;
    }
    
    // 2. Build filter based on capabilities
    let filter = JobFilter {
        models: provider.supported_models.clone(),
        max_gpu_memory: provider.gpu_memory,
        queue_types: provider.accepted_queue_types.clone(),
    };
    
    // 3. Query for matching jobs
    let candidates = query_jobs(filter).await;
    
    if candidates.is_empty() {
        return None;
    }
    
    // 4. Score jobs based on provider preferences
    let mut scored: Vec<(Job, f64)> = candidates.iter()
        .map(|job| (job.clone(), score_job_for_provider(job, provider)))
        .collect();
    
    // 5. Sort by score (highest first)
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    
    // 6. Try to claim best job
    for (job, _score) in scored {
        if try_claim_job(&job, provider).await.is_ok() {
            return Some(job);
        }
    }
    
    None
}

// Try to atomically claim a job
async fn try_claim_job(job: &Job, provider: &Provider) -> Result<()> {
    // Use optimistic locking to claim job
    let result = database.execute(
        "UPDATE jobs SET provider_id = ?, status = 'Assigned', assigned_at = ? 
         WHERE id = ? AND status = 'Queued'",
        params![provider.id, Utc::now(), job.id]
    ).await?;
    
    if result.rows_affected() == 0 {
        return Err(Error::JobAlreadyClaimed);
    }
    
    Ok(())
}
```

### Provider Polling Strategy

```rust
// Provider main loop
async fn provider_main_loop(provider: Provider) {
    loop {
        // 1. Send heartbeat
        send_heartbeat(&provider.id).await;
        
        // 2. Check for new jobs
        if provider.current_jobs < provider.max_concurrent_jobs {
            if let Some(job) = provider_pull_job(&provider).await {
                tokio::spawn(execute_job(job, provider.clone()));
            }
        }
        
        // 3. Wait before next poll (adaptive)
        let wait_time = calculate_poll_interval(&provider).await;
        tokio::time::sleep(wait_time).await;
    }
}

// Adaptive polling: poll faster when busy, slower when idle
fn calculate_poll_interval(provider: &Provider) -> Duration {
    let utilization = provider.current_jobs as f64 / 
                     provider.max_concurrent_jobs as f64;
    
    if utilization > 0.8 {
        Duration::from_secs(1)  // Poll every second when busy
    } else if utilization > 0.5 {
        Duration::from_secs(5)  // Poll every 5s when moderate
    } else {
        Duration::from_secs(15) // Poll every 15s when idle
    }
}
```

---

## Failure Handling & Recovery

### Failure Scenarios

1. **Provider Goes Offline**: Job times out, reassigned to another provider
2. **Job Execution Fails**: Job retried up to max_retries times
3. **Network Partition**: Jobs marked as stale, reassigned
4. **Invalid Results**: Provider slashed, job retried
5. **Coordinator Failure**: State recovered from blockchain anchor

### Retry Strategy

```rust
struct RetryPolicy {
    max_retries: u32,
    backoff_strategy: BackoffStrategy,
    retry_different_provider: bool,
}

enum BackoffStrategy {
    Constant(Duration),       // Wait constant time
    Linear(Duration),         // Wait n * base_duration
    Exponential(Duration),    // Wait 2^n * base_duration
}

impl RetryPolicy {
    fn should_retry(&self, job: &Job) -> bool {
        job.retry_count < self.max_retries
    }
    
    fn get_retry_delay(&self, job: &Job) -> Duration {
        match self.backoff_strategy {
            BackoffStrategy::Constant(d) => d,
            BackoffStrategy::Linear(base) => base * job.retry_count,
            BackoffStrategy::Exponential(base) => {
                base * 2_u32.pow(job.retry_count)
            }
        }
    }
    
    async fn retry_job(&self, job: &mut Job) -> Result<()> {
        if !self.should_retry(job) {
            return Err(Error::MaxRetriesExceeded);
        }
        
        job.retry_count += 1;
        
        // Exclude failed provider if needed
        if self.retry_different_provider {
            if let Some(failed_provider) = &job.provider_id {
                job.excluded_providers.push(failed_provider.clone());
            }
        }
        
        // Reset job state
        job.status = JobStatus::Queued;
        job.provider_id = None;
        job.assigned_at = None;
        job.started_at = None;
        
        // Wait before retrying
        let delay = self.get_retry_delay(job);
        tokio::time::sleep(delay).await;
        
        // Re-queue job
        submit_job(job.clone()).await?;
        
        Ok(())
    }
}
```

### Circuit Breaker Pattern

Prevent cascading failures when providers are struggling:

```rust
struct CircuitBreaker {
    failure_threshold: u32,
    timeout: Duration,
    state: Arc<Mutex<CircuitState>>,
}

enum CircuitState {
    Closed {
        failures: u32,
    },
    Open {
        opened_at: DateTime<Utc>,
    },
    HalfOpen,
}

impl CircuitBreaker {
    async fn call<F, T>(&self, provider_id: &str, f: F) -> Result<T>
    where
        F: Future<Output = Result<T>>,
    {
        let mut state = self.state.lock().await;
        
        match *state {
            CircuitState::Open { opened_at } => {
                // Check if timeout has passed
                if Utc::now() - opened_at > self.timeout {
                    *state = CircuitState::HalfOpen;
                } else {
                    return Err(Error::CircuitBreakerOpen);
                }
            }
            _ => {}
        }
        
        drop(state);
        
        // Attempt the call
        match f.await {
            Ok(result) => {
                // Success - close circuit
                let mut state = self.state.lock().await;
                *state = CircuitState::Closed { failures: 0 };
                Ok(result)
            }
            Err(err) => {
                // Failure - update circuit
                let mut state = self.state.lock().await;
                match *state {
                    CircuitState::Closed { failures } => {
                        let new_failures = failures + 1;
                        if new_failures >= self.failure_threshold {
                            *state = CircuitState::Open {
                                opened_at: Utc::now(),
                            };
                            log::warn!("Circuit breaker opened for provider {}", 
                                       provider_id);
                        } else {
                            *state = CircuitState::Closed { 
                                failures: new_failures 
                            };
                        }
                    }
                    CircuitState::HalfOpen => {
                        *state = CircuitState::Open {
                            opened_at: Utc::now(),
                        };
                    }
                    _ => {}
                }
                Err(err)
            }
        }
    }
}
```

---

## Performance Optimization

### Model Caching Strategy

Coordinate model downloads to minimize cold start times:

```rust
struct ModelCache {
    cache: Arc<DashMap<String, ModelMetadata>>,
}

struct ModelMetadata {
    model_id: String,
    size_bytes: u64,
    cached_by: Vec<String>,  // Provider IDs
    download_time: Duration,
    last_used: DateTime<Utc>,
    popularity: u64,         // Usage count
}

impl ModelCache {
    // Find providers with model cached
    async fn find_providers_with_model(&self, model_id: &str) 
        -> Vec<String> {
        if let Some(metadata) = self.cache.get(model_id) {
            metadata.cached_by.clone()
        } else {
            vec![]
        }
    }
    
    // Recommend models to cache
    async fn recommend_cache(&self, provider: &Provider) -> Vec<String> {
        let mut scored: Vec<(String, f64)> = vec![];
        
        for entry in self.cache.iter() {
            let model_id = entry.key();
            let metadata = entry.value();
            
            // Skip if already cached
            if metadata.cached_by.contains(&provider.id) {
                continue;
            }
            
            // Skip if too large for provider
            if metadata.size_bytes > provider.available_storage {
                continue;
            }
            
            // Score based on popularity and recency
            let popularity_score = metadata.popularity as f64;
            let recency_score = 1.0 / 
                (Utc::now() - metadata.last_used).num_hours() as f64;
            
            let score = popularity_score * 0.7 + recency_score * 0.3;
            
            scored.push((model_id.clone(), score));
        }
        
        // Sort by score
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        
        // Return top recommendations
        scored.iter()
            .take(5)
            .map(|(id, _)| id.clone())
            .collect()
    }
}
```

### Load Shedding

When system is overloaded, gracefully degrade:

```rust
async fn handle_overload(&self) -> Result<()> {
    let utilization = self.metrics.queue_utilization();
    
    if utilization > 0.95 {
        log::warn!("System overloaded: utilization {}%", utilization * 100.0);
        
        // 1. Reject new batch jobs
        batch_queue.set_accepting(false).await;
        
        // 2. Increase priority job cost
        priority_cost_multiplier.set(3.0).await;
        
        // 3. Notify users of delays
        broadcast_system_status(SystemStatus::Overloaded).await;
        
        // 4. Auto-scale: request more providers
        request_provider_scale_up().await;
    } else if utilization < 0.7 {
        // System recovering, restore normal operation
        batch_queue.set_accepting(true).await;
        priority_cost_multiplier.set(2.0).await;
        broadcast_system_status(SystemStatus::Normal).await;
    }
    
    Ok(())
}
```

---

## Integration with Payment Layer

The coordination layer integrates tightly with the payment/escrow system (see [LAYERED_PAYMENT_APPROACH.md](./LAYERED_PAYMENT_APPROACH.md)):

```
┌─────────────────────────────────────────────────────────────┐
│                 Payment Flow Integration                    │
│                                                              │
│  User submits job                                           │
│      ↓                                                       │
│  Payment → Layer 3 Escrow (SOL locked)                      │
│      ↓                                                       │
│  Job enters queue                                           │
│      ↓                                                       │
│  Provider claims job                                        │
│      ↓                                                       │
│  Provider executes job                                      │
│      ↓                                                       │
│  Result validated                                           │
│      ↓                                                       │
│  Escrow releases payment → Provider                         │
└─────────────────────────────────────────────────────────────┘
```

### Escrow Coordination

```rust
async fn coordinate_payment_and_execution(job: &Job) -> Result<()> {
    // 1. Verify escrow is locked
    let escrow = verify_escrow_locked(&job.escrow_tx).await?;
    
    // 2. Assign job to provider
    let provider = match_job_to_provider(job).await?;
    
    // 3. Provider executes
    let result = execute_job_on_provider(job, &provider).await?;
    
    // 4. Validate result
    validate_result(&result)?;
    
    // 5. Release payment
    release_escrow_to_provider(&escrow, &provider.wallet_address).await?;
    
    // 6. Update reputation
    update_provider_reputation(&provider.id, ReputationEvent::SuccessfulJob).await?;
    
    Ok(())
}
```

---

## API Interface

### User API (Submit Jobs)

```rust
// POST /api/v1/jobs
#[derive(Deserialize)]
struct SubmitJobRequest {
    model: String,
    parameters: JobParameters,
    queue_type: QueueType,
    escrow_tx: String,
}

#[derive(Serialize)]
struct SubmitJobResponse {
    job_id: String,
    queue_position: u32,
    estimated_wait_time: Duration,
    estimated_cost: f64,
}

async fn submit_job(req: SubmitJobRequest) -> Result<SubmitJobResponse> {
    // Create job
    let job = Job {
        id: Uuid::new_v4().to_string(),
        model: req.model,
        parameters: req.parameters,
        queue_type: req.queue_type,
        escrow_tx: req.escrow_tx,
        status: JobStatus::Queued,
        created_at: Utc::now(),
        ..Default::default()
    };
    
    // Submit to queue
    let job_id = job_queue.submit(job).await?;
    
    // Get queue position
    let position = job_queue.get_position(&job_id).await?;
    
    // Estimate wait time
    let wait_time = estimate_wait_time(&job.queue_type, position).await;
    
    Ok(SubmitJobResponse {
        job_id,
        queue_position: position,
        estimated_wait_time: wait_time,
        estimated_cost: calculate_cost(&job),
    })
}

// GET /api/v1/jobs/{job_id}
#[derive(Serialize)]
struct JobStatusResponse {
    job_id: String,
    status: JobStatus,
    provider_id: Option<String>,
    progress: Option<f64>,
    result: Option<JobResult>,
    error: Option<String>,
}

async fn get_job_status(job_id: String) -> Result<JobStatusResponse> {
    let job = state_tracker.get_job(&job_id).await?;
    
    Ok(JobStatusResponse {
        job_id: job.id,
        status: job.status,
        provider_id: job.provider_id,
        progress: estimate_progress(&job).await,
        result: job.result,
        error: job.error,
    })
}
```

### Provider API (Pull Jobs)

```rust
// GET /api/v1/provider/jobs/next
#[derive(Deserialize)]
struct PullJobRequest {
    provider_id: String,
    capabilities: ProviderCapabilities,
}

#[derive(Serialize)]
struct PullJobResponse {
    job: Option<Job>,
    wait_time: Duration,  // How long before polling again
}

async fn pull_next_job(req: PullJobRequest) -> Result<PullJobResponse> {
    let provider = provider_registry.get(&req.provider_id).await?;
    
    // Update heartbeat
    state_tracker.heartbeat(&req.provider_id).await?;
    
    // Try to get job
    let job = get_next_job(req.provider_id, req.capabilities).await;
    
    // Calculate poll interval
    let wait_time = calculate_poll_interval(&provider).await;
    
    Ok(PullJobResponse {
        job,
        wait_time,
    })
}

// POST /api/v1/provider/jobs/{job_id}/result
#[derive(Deserialize)]
struct SubmitResultRequest {
    provider_id: String,
    result: JobResult,
}

async fn submit_job_result(
    job_id: String, 
    req: SubmitResultRequest
) -> Result<()> {
    // Get job
    let mut job = state_tracker.get_job(&job_id).await?;
    
    // Verify provider owns this job
    if job.provider_id.as_ref() != Some(&req.provider_id) {
        return Err(Error::Unauthorized);
    }
    
    // Validate result
    validate_result(&req.result)?;
    
    // Update job
    job.result = Some(req.result);
    job.status = JobStatus::Completed;
    job.completed_at = Some(Utc::now());
    
    state_tracker.update_job(job).await?;
    
    // Release escrow
    release_escrow_to_provider(&job).await?;
    
    // Update metrics
    metrics.record_successful_job(&job).await;
    
    Ok(())
}
```

---

## Monitoring Dashboard

### Key Metrics to Display

```rust
#[derive(Serialize)]
struct CoordinationMetrics {
    // Queue metrics
    queue_depth: QueueDepth,
    avg_wait_time: HashMap<QueueType, Duration>,
    
    // Provider metrics
    total_providers: u64,
    active_providers: u64,
    provider_utilization: f64,
    
    // Job metrics
    jobs_per_second: f64,
    success_rate: f64,
    avg_execution_time: HashMap<String, Duration>,
    
    // Economic metrics
    volume_24h: f64,
    fees_24h: f64,
    
    // Health
    system_health: SystemHealth,
}

#[derive(Serialize)]
struct QueueDepth {
    priority: u64,
    standard: u64,
    batch: u64,
    total: u64,
}

#[derive(Serialize)]
enum SystemHealth {
    Healthy,
    Degraded { reason: String },
    Critical { reason: String },
}

// GET /api/v1/metrics
async fn get_metrics() -> Result<CoordinationMetrics> {
    Ok(CoordinationMetrics {
        queue_depth: calculate_queue_depth().await,
        avg_wait_time: calculate_avg_wait_times().await,
        total_providers: provider_registry.total_count().await,
        active_providers: provider_registry.active_count().await,
        provider_utilization: metrics.provider_utilization(),
        jobs_per_second: metrics.jobs_per_second().await,
        success_rate: metrics.success_rate(),
        avg_execution_time: metrics.avg_execution_time.clone(),
        volume_24h: metrics.volume_last_24h().await,
        fees_24h: metrics.fees_last_24h().await,
        system_health: assess_system_health().await,
    })
}
```

---

## Conclusion

This coordination layer provides:

1. **Fair Job Distribution**: Pull model lets providers choose jobs they're best suited for
2. **High Reliability**: Automatic retries, timeouts, and failover
3. **Low Latency**: Off-chain coordination with on-chain anchoring
4. **Scalability**: Can handle thousands of concurrent jobs
5. **Decentralization**: No single point of failure, provider autonomy
6. **Economic Efficiency**: Integrated with escrow payment system

The coordination layer is the **brain** of the compute cluster, ensuring jobs flow efficiently from users to providers while maintaining trustlessness through the blockchain escrow system.

---

## Next Steps

1. **Implementation**: Build coordination service in Rust
2. **Testing**: Load testing with simulated providers and jobs
3. **Monitoring**: Set up metrics and alerting
4. **Documentation**: Provider and user guides
5. **Optimization**: Profile and optimize bottlenecks
6. **Security Audit**: Review coordination logic for vulnerabilities

---

**Last Updated**: 2025-12-03  
**Status**: Architecture Design - Ready for Implementation

