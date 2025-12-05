# Coordination & Payment Integration

**Date**: 2025-12-03  
**Purpose**: Describe how the coordination layer and payment layer integrate to provide end-to-end job execution with trustless payments.

---

## Executive Summary

This document explains the integration between:
- **[Coordination Layer](../tasks-mvp/COORDINATION_LAYER.md)**: Job queuing, routing, and execution management
- **[Payment Layer](./LAYERED_PAYMENT_APPROACH.md)**: Multi-layer payment processing with blockchain escrow

Together, these systems provide a complete decentralized compute platform where users submit jobs, providers execute them, and payments are released automatically upon completion.

---

## Integration Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      USER LAYER                              │
│  Users submit jobs with payment                              │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────────────────────────┐
│                   PAYMENT LAYER                              │
│                                                              │
│  Layer 1: Fiat Gateway ────┐                                │
│  Layer 2: API Payments ────┼───→ Convert to SOL             │
│  Layer 3: Direct SOL ──────┘                                │
│                             ↓                                │
│                    Lock in Escrow Smart Contract            │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────────────────────────┐
│                COORDINATION LAYER                            │
│                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │ Job Queue    │→ │ Task Router  │→ │ State Tracker│     │
│  └──────────────┘  └──────────────┘  └──────────────┘     │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────────────────────────┐
│                   PROVIDER LAYER                             │
│  Providers pull jobs, execute, return results                │
└────────────┬─────────────────────────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────────────────────────┐
│              PAYMENT RELEASE (Automatic)                     │
│  Smart contract releases escrow to provider                  │
└─────────────────────────────────────────────────────────────┘
```

---

## End-to-End Flow

### Phase 1: Job Submission with Payment

```
┌──────────────────────────────────────────────────────────────┐
│  1. User Submits Job                                         │
│     - Model: "stable-diffusion-v1-5"                         │
│     - Prompt: "a sunset over mountains"                      │
│     - Queue Type: Standard                                   │
│     - Payment: $2.00 USD                                     │
└──────────────┬───────────────────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────────────────────────────────┐
│  2. Payment Processing (Layer 1/2/3)                         │
│                                                               │
│  IF Layer 1 (Credit Card):                                   │
│     → Stripe processes $2.00                                 │
│     → Convert to SOL (~0.02 SOL)                             │
│     → Deposit to user's account                              │
│                                                               │
│  IF Layer 2 (API with USDC):                                 │
│     → Accept USDC payment                                    │
│     → Convert to SOL                                         │
│     → Credit to account balance                              │
│                                                               │
│  IF Layer 3 (Direct SOL):                                    │
│     → User directly sends SOL                                │
│     → No conversion needed                                   │
└──────────────┬───────────────────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────────────────────────────────┐
│  3. Lock Payment in Escrow                                   │
│     - Create escrow account on Solana                        │
│     - Lock 0.02 SOL in smart contract                        │
│     - Link escrow to job ID                                  │
│     - Get transaction signature                              │
└──────────────┬───────────────────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────────────────────────────────┐
│  4. Submit Job to Coordination Layer                         │
│     - Job enters appropriate queue (Standard)                │
│     - Job includes escrow_tx signature                       │
│     - Status: Queued                                         │
└──────────────────────────────────────────────────────────────┘
```

### Phase 2: Job Execution

```
┌──────────────────────────────────────────────────────────────┐
│  5. Provider Pulls Job                                       │
│     - Provider queries for jobs matching capabilities        │
│     - Coordination layer finds best match                    │
│     - Provider claims job (atomic operation)                 │
│     - Status: Assigned → Running                             │
└──────────────┬───────────────────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────────────────────────────────┐
│  6. Provider Executes Job                                    │
│     - Load model (from cache if available)                   │
│     - Run inference with parameters                          │
│     - Generate result (image)                                │
│     - Validate output                                        │
└──────────────┬───────────────────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────────────────────────────────┐
│  7. Submit Result                                            │
│     - Upload result to storage                               │
│     - Submit result hash to coordination layer               │
│     - Status: Completed                                      │
└──────────────┬───────────────────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────────────────────────────────┐
│  8. Validate Result                                          │
│     - Coordination layer validates result                    │
│     - Check result hash matches                              │
│     - Verify output format correct                           │
└──────────────┬───────────────────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────────────────────────────────┐
│  9. Release Payment Automatically                            │
│     - Smart contract triggered                               │
│     - 0.02 SOL released from escrow                          │
│     - Sent to provider's wallet                              │
│     - Transaction recorded on-chain                          │
└──────────────┬───────────────────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────────────────────────────────┐
│  10. User Receives Result                                    │
│     - Result URL provided to user                            │
│     - Image available for download                           │
│     - Transaction complete                                   │
└──────────────────────────────────────────────────────────────┘
```

---

## Failure Scenarios & Payment Handling

### Scenario 1: Provider Times Out

```
Job assigned to Provider A
   ↓
Provider A doesn't respond (>5 minutes)
   ↓
Coordination Layer detects timeout
   ↓
Job status: Queued (retry)
   ↓
Payment remains in escrow (not released)
   ↓
Job reassigned to Provider B
   ↓
Provider B completes successfully
   ↓
Payment released to Provider B
   ↓
Provider A reputation slashed
```

**Payment Protection**: Escrow not released until valid result received.

### Scenario 2: Job Fails After Max Retries

```
Job assigned to Provider A → Fails
   ↓
Retry 1: Provider B → Fails
   ↓
Retry 2: Provider C → Fails
   ↓
Max retries (3) exceeded
   ↓
Job status: Failed
   ↓
Refund escrow to user automatically
   ↓
User receives full refund
   ↓
Failed providers' reputations slashed
```

**Payment Protection**: User gets full refund if job can't be completed.

### Scenario 3: Invalid Result Submitted

```
Provider submits result
   ↓
Coordination layer validates
   ↓
Validation fails (corrupt image, wrong format)
   ↓
Result rejected
   ↓
Payment NOT released
   ↓
Job requeued
   ↓
Provider reputation slashed
```

**Payment Protection**: Only valid results trigger payment release.

### Scenario 4: User Cancels Job

```
Job in queue (not yet assigned)
   ↓
User cancels job
   ↓
Job removed from queue
   ↓
Refund escrow to user (minus small cancellation fee)
   ↓
Job status: Cancelled
```

**Payment Protection**: User can cancel before execution starts.

---

## Smart Contract Integration

### Escrow Contract Interface

```rust
// Solana program interface
pub enum EscrowInstruction {
    /// Create new escrow account
    /// Accounts:
    /// 0. [signer] User
    /// 1. [writable] Escrow account
    /// 2. [writable] User's token account (SOL)
    CreateEscrow {
        job_id: String,
        amount: u64,
        provider: Pubkey,
        timeout: i64,
    },
    
    /// Release payment to provider (only callable by coordinator)
    /// Accounts:
    /// 0. [signer] Coordinator authority
    /// 1. [writable] Escrow account
    /// 2. [writable] Provider's token account
    ReleasePayment {
        job_id: String,
        result_hash: String,
    },
    
    /// Refund to user (timeout or failure)
    /// Accounts:
    /// 0. [signer] Coordinator authority
    /// 1. [writable] Escrow account
    /// 2. [writable] User's token account
    RefundPayment {
        job_id: String,
        reason: RefundReason,
    },
}

pub enum RefundReason {
    Timeout,
    MaxRetriesExceeded,
    UserCancelled,
    ProviderFailed,
}
```

### Coordinator-Escrow Communication

```rust
// Coordination layer calls escrow contract
async fn release_payment_to_provider(job: &Job) -> Result<()> {
    // 1. Prepare transaction
    let instruction = EscrowInstruction::ReleasePayment {
        job_id: job.id.clone(),
        result_hash: job.result.as_ref().unwrap().hash.clone(),
    };
    
    // 2. Get accounts
    let accounts = vec![
        AccountMeta::new(coordinator_authority, true),
        AccountMeta::new(job.escrow_account, false),
        AccountMeta::new(provider.wallet_address, false),
    ];
    
    // 3. Create transaction
    let tx = Transaction::new_with_payer(
        &[Instruction {
            program_id: ESCROW_PROGRAM_ID,
            accounts,
            data: instruction.pack(),
        }],
        Some(&coordinator_authority),
    );
    
    // 4. Sign and send
    let signature = send_and_confirm_transaction(&tx).await?;
    
    log::info!("Payment released: {}", signature);
    
    Ok(())
}

async fn refund_to_user(job: &Job, reason: RefundReason) -> Result<()> {
    // Similar to release, but refunds to user instead
    let instruction = EscrowInstruction::RefundPayment {
        job_id: job.id.clone(),
        reason,
    };
    
    // ... rest of transaction building and sending
    
    log::info!("Refund issued: {:?}", reason);
    
    Ok(())
}
```

---

## Cost Calculation & Distribution

### Job Cost Components

```rust
struct JobCost {
    base_cost: f64,           // Base cost for computation
    queue_multiplier: f64,    // 0.5x, 1x, or 2x based on queue
    model_premium: f64,       // Extra cost for specialized models
    provider_rate: f64,       // Provider's rate
    platform_fee: f64,        // Platform fee (5%)
    
    total: f64,               // Total user pays
    provider_receives: f64,   // What provider gets
}

impl JobCost {
    fn calculate(job: &Job, provider: &Provider) -> Self {
        // Base cost calculation
        let base_cost = estimate_compute_cost(&job.model, &job.parameters);
        
        // Queue multiplier
        let queue_multiplier = match job.queue_type {
            QueueType::Priority => 2.0,
            QueueType::Standard => 1.0,
            QueueType::Batch => 0.5,
        };
        
        // Model premium (if specialized/rare model)
        let model_premium = calculate_model_premium(&job.model);
        
        // Provider's rate
        let provider_rate = provider.base_rate;
        
        // Calculate total
        let subtotal = base_cost * queue_multiplier * provider_rate + model_premium;
        let platform_fee = subtotal * 0.05; // 5% platform fee
        let total = subtotal + platform_fee;
        
        // Provider receives subtotal (no platform fee deduction)
        let provider_receives = subtotal;
        
        JobCost {
            base_cost,
            queue_multiplier,
            model_premium,
            provider_rate,
            platform_fee,
            total,
            provider_receives,
        }
    }
}
```

### Payment Distribution

```
User pays: 0.02 SOL ($2.00)
   │
   ├─→ Provider receives: 0.019 SOL ($1.90) - 95%
   │
   └─→ Platform fee: 0.001 SOL ($0.10) - 5%
       (goes to platform treasury for infrastructure costs)
```

---

## Queue Priority & Payment Relationship

### Priority Queue (Express)

- **Cost**: 2x standard rate
- **User Experience**: Job jumps to front of queue
- **Provider Incentive**: Higher payment attracts providers
- **Use Case**: Real-time applications, urgent requests

### Standard Queue (Normal)

- **Cost**: 1x standard rate
- **User Experience**: Fair FIFO queuing
- **Provider Incentive**: Standard payment
- **Use Case**: Most user requests

### Batch Queue (Economy)

- **Cost**: 0.5x standard rate
- **User Experience**: Best effort, may wait longer
- **Provider Incentive**: Lower payment, but consistent work
- **Use Case**: Bulk processing, non-urgent tasks

**Payment Locked Regardless of Queue**: All queue types lock payment in escrow upfront.

---

## Provider Reputation & Payments

### Reputation Score Calculation

```rust
fn calculate_reputation(provider: &Provider) -> f64 {
    let success_rate = provider.successful_jobs as f64 / provider.total_jobs as f64;
    let timeout_penalty = provider.timeout_count as f64 * -5.0;
    let slash_penalty = provider.slash_count as f64 * -10.0;
    
    let base_score = 100.0;
    let score = base_score * success_rate + timeout_penalty + slash_penalty;
    
    // Clamp between 0 and 100
    score.max(0.0).min(100.0)
}
```

### Reputation Affects Matching

```rust
// In matching algorithm
if provider.reputation_score < 70.0 {
    // Low reputation providers get fewer jobs
    return None;
}

if provider.reputation_score > 90.0 {
    // High reputation providers get bonus in scoring
    score += 10.0;
}
```

### Slashing Mechanism

When provider misbehaves:
1. **Reputation Score Reduced**: -10 points per slash
2. **No Payment Released**: Escrow refunded to user or reassigned
3. **Temporary Ban**: If score drops below 50, temporary suspension
4. **Permanent Ban**: If score drops below 20, permanent removal

---

## Monitoring & Observability

### Key Metrics to Track

```rust
struct IntegrationMetrics {
    // Payment metrics
    payments_locked_24h: f64,        // Total SOL locked in escrow
    payments_released_24h: f64,      // Total SOL released to providers
    payments_refunded_24h: f64,      // Total SOL refunded to users
    avg_payment_per_job: f64,        // Average job payment
    
    // Coordination metrics
    jobs_submitted_24h: u64,
    jobs_completed_24h: u64,
    jobs_failed_24h: u64,
    avg_time_to_completion: Duration,
    
    // Integration health
    escrow_sync_lag: Duration,       // Time between job completion and payment release
    payment_success_rate: f64,       // % of successful payment releases
    refund_rate: f64,                // % of jobs resulting in refunds
}
```

### Alerting Thresholds

```rust
// Alert if payment release lag is high
if metrics.escrow_sync_lag > Duration::from_secs(60) {
    alert::send("Escrow sync lagging behind job completion");
}

// Alert if refund rate is high
if metrics.refund_rate > 0.1 {  // >10% refunds
    alert::send("High refund rate detected - investigate provider issues");
}

// Alert if escrow balance is low
if escrow_balance < min_required_balance {
    alert::send("Escrow balance critically low");
}
```

---

## Security Considerations

### Payment Security

1. **Escrow Lock Before Queue**: Job only enters queue after payment locked
2. **Atomic Payment Release**: Payment release is atomic (success or fail, no partial)
3. **Timeout Protection**: Automatic refund if job exceeds timeout
4. **Double-Spend Prevention**: Job ID linked to escrow, one payment per job
5. **Replay Attack Prevention**: Transaction signatures unique

### Coordination Security

1. **Provider Authentication**: Cryptographic proof of identity
2. **Result Validation**: Hash verification before payment release
3. **Job Ownership**: Only assigned provider can submit result
4. **Rate Limiting**: Prevent queue flooding
5. **DDoS Protection**: Queue depth limits and priority throttling

---

## Testing Strategy

### Integration Tests

```rust
#[tokio::test]
async fn test_end_to_end_job_flow() {
    // 1. Setup test environment
    let coordinator = setup_coordinator().await;
    let payment_layer = setup_payment_layer().await;
    let test_user = create_test_user().await;
    let test_provider = register_test_provider().await;
    
    // 2. User submits job with payment
    let job = submit_job_with_payment(&test_user, JobRequest {
        model: "test-model".into(),
        prompt: "test prompt".into(),
        queue_type: QueueType::Standard,
    }).await.unwrap();
    
    // 3. Verify payment locked
    let escrow = get_escrow_account(&job.escrow_tx).await.unwrap();
    assert_eq!(escrow.amount, job.cost);
    assert_eq!(escrow.status, EscrowStatus::Locked);
    
    // 4. Provider pulls and executes job
    let pulled_job = provider_pull_job(&test_provider).await.unwrap();
    assert_eq!(pulled_job.id, job.id);
    
    let result = execute_job_locally(&pulled_job).await;
    submit_result(&test_provider, &pulled_job, result).await.unwrap();
    
    // 5. Verify payment released
    tokio::time::sleep(Duration::from_secs(2)).await; // Allow processing
    let escrow = get_escrow_account(&job.escrow_tx).await.unwrap();
    assert_eq!(escrow.status, EscrowStatus::Released);
    
    // 6. Verify provider received payment
    let provider_balance = get_balance(&test_provider.wallet).await.unwrap();
    assert!(provider_balance >= job.cost * 0.95); // Account for fees
    
    // 7. Verify job completed
    let final_job = get_job(&job.id).await.unwrap();
    assert_eq!(final_job.status, JobStatus::Completed);
}

#[tokio::test]
async fn test_timeout_refund() {
    // Test that timeout results in automatic refund
    // ...
}

#[tokio::test]
async fn test_provider_failure_retry() {
    // Test that provider failure triggers retry with payment still locked
    // ...
}
```

---

## Performance Optimization

### Batch Payment Processing

Instead of releasing payment individually for each job, batch process:

```rust
async fn batch_process_payments() -> Result<()> {
    // Collect all completed jobs pending payment
    let pending = get_completed_jobs_pending_payment().await?;
    
    if pending.is_empty() {
        return Ok(());
    }
    
    // Group by provider
    let mut by_provider: HashMap<String, Vec<Job>> = HashMap::new();
    for job in pending {
        by_provider.entry(job.provider_id.clone().unwrap())
            .or_insert_with(Vec::new)
            .push(job);
    }
    
    // Process in parallel
    let tasks: Vec<_> = by_provider.into_iter()
        .map(|(provider_id, jobs)| {
            tokio::spawn(async move {
                batch_release_to_provider(&provider_id, &jobs).await
            })
        })
        .collect();
    
    // Wait for all
    for task in tasks {
        task.await??;
    }
    
    Ok(())
}
```

**Benefit**: Reduce transaction fees by batching multiple payments into single transaction.

---

## Conclusion

The integration between the coordination layer and payment layer provides:

1. **Trustless Execution**: Jobs execute with guaranteed payment
2. **Automatic Payment**: No manual intervention needed
3. **Fair Distribution**: Jobs matched to best providers
4. **Failure Protection**: Automatic refunds and retries
5. **Economic Incentives**: Reputation and payment tied together
6. **Scalability**: Can handle thousands of jobs per second
7. **Security**: Cryptographic guarantees at every step

This integrated system is the foundation of the decentralized compute cluster, enabling users to pay for compute and providers to earn reliably without requiring trust in any central authority.

---

## Related Documentation

- **[Coordination Layer](../tasks-mvp/COORDINATION_LAYER.md)** - Complete coordination architecture
- **[Layered Payment Approach](./LAYERED_PAYMENT_APPROACH.md)** - Payment system design
- **[Solana Cloud Run Integration](./SOLANA_CLOUDRUN_INTEGRATION.md)** - Infrastructure integration
- **[Provider Guide](../PROVIDER_GUIDE.md)** - Guide for providers

---

**Last Updated**: 2025-12-03  
**Status**: Architecture Integration - Ready for Implementation

