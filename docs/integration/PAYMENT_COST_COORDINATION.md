# Payment & Cost Coordination for Server Containers

## Overview

This document outlines the architecture and implementation for coordinating payments and tracking costs associated with server containers (Cloud Run, Docker, etc.) in the decentralized compute cluster platform. The system ensures users are fully accountable for all costs incurred while maintaining transparency and trustless payment processing.

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [Cost Tracking System](#cost-tracking-system)
3. [Payment Escrow & Release](#payment-escrow--release)
4. [User Cost Accountability](#user-cost-accountability)
5. [Cloud Run Cost Integration](#cloud-run-cost-integration)
6. [Cost Metering & Billing](#cost-metering--billing)
7. [Payment Reconciliation](#payment-reconciliation)
8. [Cost Allocation](#cost-allocation)
9. [Implementation](#implementation)
10. [Monitoring & Reporting](#monitoring--reporting)

---

## Architecture Overview

### Cost Coordination Flow

```
┌─────────────────────────────────────────────────────────────┐
│         User Submits Job                                     │
│  - Deposits payment to Solana escrow                        │
│  - Specifies cost limits                                     │
└──────────────────────┬───────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│         Cost Estimation Service                              │
│  - Estimates execution cost                                  │
│  - Validates escrow amount                                  │
│  - Sets cost limits                                          │
└──────────────────────┬───────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│         Job Execution (Cloud Run / Container)               │
│  - Real-time cost tracking                                  │
│  - Resource usage metering                                  │
│  - Cost accumulation                                        │
└──────────────────────┬───────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│         Cost Metering Service                                │
│  - Collects usage metrics                                   │
│  - Calculates actual costs                                  │
│  - Reports to Solana                                        │
└──────────────────────┬───────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│         Payment Processing                                   │
│  - Verify costs                                             │
│  - Release payment from escrow                              │
│  - Handle refunds if under budget                           │
└─────────────────────────────────────────────────────────────┘
```

### Key Components

1. **Cost Estimation Service**: Estimates costs before execution
2. **Cost Metering Service**: Tracks real-time resource usage
3. **Payment Escrow (Solana)**: Holds user payments securely
4. **Cost Reconciliation**: Matches estimated vs actual costs
5. **Billing System**: Generates invoices and cost reports

---

## Cost Tracking System

### Cost Model

```rust
// cost-tracking/src/models.rs
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CostBreakdown {
    pub compute_cost: f64,        // CPU/GPU compute time
    pub memory_cost: f64,         // Memory usage
    pub storage_cost: f64,        // Storage I/O
    pub network_cost: f64,        // Network egress
    pub model_loading_cost: f64,  // Model download/cache
    pub total_cost: f64,
}

#[derive(Clone, Debug)]
pub struct ResourceUsage {
    pub cpu_seconds: f64,
    pub memory_gb_seconds: f64,
    pub storage_gb_seconds: f64,
    pub network_gb: f64,
    pub gpu_seconds: Option<f64>,
    pub execution_time_seconds: f64,
}

#[derive(Clone, Debug)]
pub struct CostRate {
    pub cpu_per_second: f64,      // $0.00001 per CPU-second
    pub memory_per_gb_second: f64, // $0.000001 per GB-second
    pub storage_per_gb_second: f64, // $0.0000001 per GB-second
    pub network_per_gb: f64,       // $0.12 per GB
    pub gpu_per_second: Option<f64>, // $0.001 per GPU-second
}
```

### Real-Time Cost Tracking

```rust
// cost-tracking/src/tracker.rs
use tokio::time::{interval, Duration};

pub struct CostTracker {
    job_id: String,
    cost_rate: CostRate,
    usage: Arc<RwLock<ResourceUsage>>,
    cost_accumulator: Arc<RwLock<CostBreakdown>>,
    reporting_interval: Duration,
}

impl CostTracker {
    pub fn new(job_id: String, cost_rate: CostRate) -> Self {
        Self {
            job_id,
            cost_rate,
            usage: Arc::new(RwLock::new(ResourceUsage::default())),
            cost_accumulator: Arc::new(RwLock::new(CostBreakdown::default())),
            reporting_interval: Duration::from_secs(10), // Report every 10 seconds
        }
    }
    
    pub async fn start_tracking(&self) -> Result<()> {
        let mut interval = interval(self.reporting_interval);
        let usage = self.usage.clone();
        let cost_accumulator = self.cost_accumulator.clone();
        let cost_rate = self.cost_rate.clone();
        let job_id = self.job_id.clone();
        
        tokio::spawn(async move {
            loop {
                interval.tick().await;
                
                // Collect current resource usage
                let current_usage = Self::collect_usage().await;
                
                // Calculate incremental cost
                let incremental_cost = Self::calculate_cost(&current_usage, &cost_rate);
                
                // Update accumulator
                {
                    let mut acc = cost_accumulator.write().await;
                    acc.compute_cost += incremental_cost.compute_cost;
                    acc.memory_cost += incremental_cost.memory_cost;
                    acc.storage_cost += incremental_cost.storage_cost;
                    acc.network_cost += incremental_cost.network_cost;
                    acc.total_cost += incremental_cost.total_cost;
                }
                
                // Report to Solana (async, don't block)
                Self::report_cost_to_solana(&job_id, &cost_accumulator.read().await).await;
            }
        });
        
        Ok(())
    }
    
    async fn collect_usage() -> ResourceUsage {
        // Collect from container metrics (cgroups, Docker stats, etc.)
        // This would integrate with container runtime APIs
        ResourceUsage {
            cpu_seconds: 0.0,
            memory_gb_seconds: 0.0,
            storage_gb_seconds: 0.0,
            network_gb: 0.0,
            gpu_seconds: None,
            execution_time_seconds: 0.0,
        }
    }
    
    fn calculate_cost(usage: &ResourceUsage, rate: &CostRate) -> CostBreakdown {
        CostBreakdown {
            compute_cost: usage.cpu_seconds * rate.cpu_per_second,
            memory_cost: usage.memory_gb_seconds * rate.memory_per_gb_second,
            storage_cost: usage.storage_gb_seconds * rate.storage_per_gb_second,
            network_cost: usage.network_gb * rate.network_per_gb,
            model_loading_cost: 0.0, // One-time cost
            total_cost: 0.0, // Sum of above
        }
    }
    
    async fn report_cost_to_solana(job_id: &str, cost: &CostBreakdown) {
        // Update cost on Solana program
        // This would call the Solana program to update job cost
    }
    
    pub async fn get_total_cost(&self) -> f64 {
        self.cost_accumulator.read().await.total_cost
    }
    
    pub async fn get_cost_breakdown(&self) -> CostBreakdown {
        self.cost_accumulator.read().await.clone()
    }
}
```

### Cloud Run Cost Integration

```typescript
// cost-tracking/src/cloudrun_metering.ts
import { CloudRun } from '@google-cloud/run';

export class CloudRunCostMetering {
    private cloudRun: CloudRun;
    private billingClient: any; // Google Cloud Billing API
    
    async trackCloudRunCosts(serviceName: string, jobId: string) {
        // 1. Get Cloud Run service metrics
        const metrics = await this.getServiceMetrics(serviceName);
        
        // 2. Calculate costs based on Cloud Run pricing
        const costs = this.calculateCloudRunCosts(metrics);
        
        // 3. Report to cost tracking system
        await this.reportCosts(jobId, costs);
    }
    
    private async getServiceMetrics(serviceName: string) {
        // Query Cloud Monitoring API for:
        // - Request count
        // - CPU utilization
        // - Memory utilization
        // - Execution time
        // - Network egress
        
        return {
            requestCount: 0,
            cpuSeconds: 0,
            memoryGbSeconds: 0,
            executionTimeSeconds: 0,
            networkGb: 0,
        };
    }
    
    private calculateCloudRunCosts(metrics: any): CostBreakdown {
        // Cloud Run pricing (as of 2024):
        // - CPU: $0.00002400 per vCPU-second
        // - Memory: $0.00000250 per GiB-second
        // - Requests: $0.40 per million requests
        // - Network: $0.12 per GB egress
        
        return {
            compute_cost: metrics.cpuSeconds * 0.00002400,
            memory_cost: metrics.memoryGbSeconds * 0.00000250,
            storage_cost: 0, // Included in compute
            network_cost: metrics.networkGb * 0.12,
            request_cost: (metrics.requestCount / 1_000_000) * 0.40,
            total_cost: 0, // Sum of above
        };
    }
    
    private async reportCosts(jobId: string, costs: CostBreakdown) {
        // Report to Solana cost tracking
        await this.updateCostOnSolana(jobId, costs);
    }
}
```

---

## Payment Escrow & Release

### Solana Escrow Account

```rust
// solana-program/src/escrow.rs
use anchor_lang::prelude::*;

#[account]
pub struct PaymentEscrow {
    pub job_id: String,
    pub client: Pubkey,
    pub provider: Pubkey,
    pub amount: u64,              // Amount in lamports (SOL)
    pub estimated_cost: u64,      // Estimated cost
    pub actual_cost: Option<u64>,  // Actual cost (set after execution)
    pub status: EscrowStatus,
    pub created_at: i64,
    pub released_at: Option<i64>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq)]
pub enum EscrowStatus {
    Deposited,      // Payment deposited, waiting for execution
    InProgress,     // Job executing, costs accumulating
    Completed,      // Job completed, payment ready to release
    Released,       // Payment released to provider
    Refunded,       // Payment refunded to client (if cancelled)
}

// Deposit payment to escrow
pub fn deposit_payment(
    ctx: Context<DepositPayment>,
    job_id: String,
    amount: u64,
    estimated_cost: u64,
) -> Result<()> {
    require!(
        amount >= estimated_cost,
        ErrorCode::InsufficientPayment
    );
    
    let escrow = &mut ctx.accounts.escrow;
    escrow.job_id = job_id;
    escrow.client = ctx.accounts.client.key();
    escrow.amount = amount;
    escrow.estimated_cost = estimated_cost;
    escrow.status = EscrowStatus::Deposited;
    escrow.created_at = Clock::get()?.unix_timestamp;
    
    // Transfer SOL from client to escrow account
    anchor_lang::solana_program::program::invoke(
        &anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.client.key(),
            &ctx.accounts.escrow.key(),
            amount,
        ),
        &[
            ctx.accounts.client.to_account_info(),
            ctx.accounts.escrow.to_account_info(),
        ],
    )?;
    
    Ok(())
}

// Update cost during execution
pub fn update_cost(
    ctx: Context<UpdateCost>,
    actual_cost: u64,
) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    
    require!(
        escrow.status == EscrowStatus::InProgress,
        ErrorCode::InvalidEscrowStatus
    );
    
    escrow.actual_cost = Some(actual_cost);
    
    // Check if cost exceeds escrow amount
    if actual_cost > escrow.amount {
        // Mark for additional payment or cancellation
        msg!("Cost exceeds escrow amount: {} > {}", actual_cost, escrow.amount);
    }
    
    Ok(())
}

// Release payment to provider
pub fn release_payment(
    ctx: Context<ReleasePayment>,
) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    
    require!(
        escrow.status == EscrowStatus::Completed,
        ErrorCode::InvalidEscrowStatus
    );
    
    let actual_cost = escrow.actual_cost
        .ok_or(ErrorCode::CostNotSet)?;
    
    require!(
        actual_cost <= escrow.amount,
        ErrorCode::CostExceedsEscrow
    );
    
    // Transfer payment to provider
    **ctx.accounts.provider.try_borrow_mut_lamports()? += actual_cost;
    **ctx.accounts.escrow.try_borrow_mut_lamports()? -= actual_cost;
    
    // Refund excess if any
    let refund = escrow.amount - actual_cost;
    if refund > 0 {
        **ctx.accounts.client.try_borrow_mut_lamports()? += refund;
        **ctx.accounts.escrow.try_borrow_mut_lamports()? -= refund;
    }
    
    escrow.status = EscrowStatus::Released;
    escrow.released_at = Some(Clock::get()?.unix_timestamp);
    
    Ok(())
}

// Refund payment to client (if job cancelled)
pub fn refund_payment(
    ctx: Context<RefundPayment>,
) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    
    require!(
        escrow.status == EscrowStatus::Deposited || 
        escrow.status == EscrowStatus::InProgress,
        ErrorCode::InvalidEscrowStatus
    );
    
    // Refund full amount
    **ctx.accounts.client.try_borrow_mut_lamports()? += escrow.amount;
    **ctx.accounts.escrow.try_borrow_mut_lamports()? -= escrow.amount;
    
    escrow.status = EscrowStatus::Refunded;
    
    Ok(())
}
```

---

## User Cost Accountability

### Cost Limits & Budgets

```rust
// cost-tracking/src/budget.rs
#[derive(Clone, Debug)]
pub struct CostBudget {
    pub job_id: String,
    pub user_id: String,
    pub max_cost: f64,           // Maximum allowed cost
    pub estimated_cost: f64,      // Estimated cost
    pub current_cost: f64,        // Current accumulated cost
    pub alert_threshold: f64,     // Alert at 80% of budget
    pub hard_limit: bool,         // Stop execution if exceeded
}

pub struct BudgetManager {
    budgets: Arc<RwLock<HashMap<String, CostBudget>>>,
}

impl BudgetManager {
    pub async fn create_budget(
        &self,
        job_id: String,
        user_id: String,
        estimated_cost: f64,
        max_cost_multiplier: f64, // e.g., 1.5x estimated
    ) -> Result<CostBudget> {
        let max_cost = estimated_cost * max_cost_multiplier;
        let alert_threshold = max_cost * 0.8;
        
        let budget = CostBudget {
            job_id: job_id.clone(),
            user_id,
            max_cost,
            estimated_cost,
            current_cost: 0.0,
            alert_threshold,
            hard_limit: true,
        };
        
        self.budgets.write().await.insert(job_id, budget.clone());
        Ok(budget)
    }
    
    pub async fn check_budget(&self, job_id: &str, current_cost: f64) -> Result<BudgetStatus> {
        let budgets = self.budgets.read().await;
        let budget = budgets.get(job_id)
            .ok_or_else(|| anyhow!("Budget not found"))?;
        
        // Update current cost
        drop(budgets);
        {
            let mut budgets = self.budgets.write().await;
            budgets.get_mut(job_id).unwrap().current_cost = current_cost;
        }
        
        let budget = self.budgets.read().await.get(job_id).unwrap();
        
        if current_cost >= budget.max_cost {
            if budget.hard_limit {
                return Ok(BudgetStatus::Exceeded);
            } else {
                return Ok(BudgetStatus::Warning);
            }
        } else if current_cost >= budget.alert_threshold {
            return Ok(BudgetStatus::Warning);
        }
        
        Ok(BudgetStatus::WithinBudget)
    }
    
    pub async fn get_budget(&self, job_id: &str) -> Option<CostBudget> {
        self.budgets.read().await.get(job_id).cloned()
    }
}

#[derive(Debug, PartialEq)]
pub enum BudgetStatus {
    WithinBudget,
    Warning,
    Exceeded,
}
```

### Cost Attribution

```rust
// cost-tracking/src/attribution.rs
#[derive(Clone, Debug)]
pub struct CostAttribution {
    pub job_id: String,
    pub user_id: String,
    pub project_id: Option<String>,
    pub cost_center: Option<String>,
    pub tags: HashMap<String, String>,
    pub cost_breakdown: CostBreakdown,
    pub timestamp: i64,
}

pub struct AttributionManager {
    attributions: Arc<RwLock<Vec<CostAttribution>>>,
}

impl AttributionManager {
    pub async fn attribute_cost(
        &self,
        job_id: String,
        user_id: String,
        cost: CostBreakdown,
        metadata: AttributionMetadata,
    ) -> Result<()> {
        let attribution = CostAttribution {
            job_id,
            user_id,
            project_id: metadata.project_id,
            cost_center: metadata.cost_center,
            tags: metadata.tags,
            cost_breakdown: cost,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)?
                .as_secs() as i64,
        };
        
        self.attributions.write().await.push(attribution);
        
        // Also store on Solana for immutable record
        self.store_on_solana(&attribution).await?;
        
        Ok(())
    }
    
    pub async fn get_user_costs(
        &self,
        user_id: &str,
        start_time: Option<i64>,
        end_time: Option<i64>,
    ) -> Vec<CostAttribution> {
        let attributions = self.attributions.read().await;
        
        attributions
            .iter()
            .filter(|a| {
                a.user_id == user_id &&
                (start_time.is_none() || a.timestamp >= start_time.unwrap()) &&
                (end_time.is_none() || a.timestamp <= end_time.unwrap())
            })
            .cloned()
            .collect()
    }
    
    pub async fn get_total_user_cost(
        &self,
        user_id: &str,
        period: TimePeriod,
    ) -> f64 {
        let attributions = self.get_user_costs(user_id, period.start, period.end).await;
        
        attributions
            .iter()
            .map(|a| a.cost_breakdown.total_cost)
            .sum()
    }
}
```

---

## Cloud Run Cost Integration

### Real-Time Cost Collection

```typescript
// cost-tracking/src/cloudrun_collector.ts
import { Monitoring } from '@google-cloud/monitoring';
import { Billing } from '@google-cloud/billing';

export class CloudRunCostCollector {
    private monitoring: Monitoring;
    private billing: Billing;
    
    async collectCostsForJob(
        serviceName: string,
        jobId: string,
        startTime: Date,
        endTime: Date
    ): Promise<CostBreakdown> {
        // 1. Get Cloud Run metrics
        const metrics = await this.getMetrics(serviceName, startTime, endTime);
        
        // 2. Get billing data
        const billingData = await this.getBillingData(serviceName, startTime, endTime);
        
        // 3. Calculate costs
        const costs = this.calculateCosts(metrics, billingData);
        
        // 4. Store cost attribution
        await this.storeCostAttribution(jobId, costs);
        
        return costs;
    }
    
    private async getMetrics(
        serviceName: string,
        startTime: Date,
        endTime: Date
    ) {
        const projectId = process.env.GCP_PROJECT_ID;
        const filter = `
            resource.type="cloud_run_revision"
            resource.labels.service_name="${serviceName}"
        `;
        
        // Query CPU utilization
        const cpuData = await this.monitoring.listTimeSeries({
            name: `projects/${projectId}`,
            filter: `${filter} metric.type="run.googleapis.com/container/cpu/utilizations"`,
            interval: {
                startTime: { seconds: Math.floor(startTime.getTime() / 1000) },
                endTime: { seconds: Math.floor(endTime.getTime() / 1000) },
            },
        });
        
        // Query memory utilization
        const memoryData = await this.monitoring.listTimeSeries({
            name: `projects/${projectId}`,
            filter: `${filter} metric.type="run.googleapis.com/container/memory/utilizations"`,
            interval: {
                startTime: { seconds: Math.floor(startTime.getTime() / 1000) },
                endTime: { seconds: Math.floor(endTime.getTime() / 1000) },
            },
        });
        
        // Query request count
        const requestData = await this.monitoring.listTimeSeries({
            name: `projects/${projectId}`,
            filter: `${filter} metric.type="run.googleapis.com/request_count"`,
            interval: {
                startTime: { seconds: Math.floor(startTime.getTime() / 1000) },
                endTime: { seconds: Math.floor(endTime.getTime() / 1000) },
            },
        });
        
        return {
            cpu: cpuData,
            memory: memoryData,
            requests: requestData,
        };
    }
    
    private calculateCosts(metrics: any, billingData: any): CostBreakdown {
        // Calculate based on Cloud Run pricing
        // CPU: $0.00002400 per vCPU-second
        // Memory: $0.00000250 per GiB-second
        // Requests: $0.40 per million requests
        
        const cpuSeconds = this.calculateCpuSeconds(metrics.cpu);
        const memoryGbSeconds = this.calculateMemoryGbSeconds(metrics.memory);
        const requestCount = this.calculateRequestCount(metrics.requests);
        
        return {
            compute_cost: cpuSeconds * 0.00002400,
            memory_cost: memoryGbSeconds * 0.00000250,
            storage_cost: 0,
            network_cost: 0, // Tracked separately
            request_cost: (requestCount / 1_000_000) * 0.40,
            total_cost: 0, // Sum of above
        };
    }
}
```

---

## Cost Metering & Billing

### Metering Service

```rust
// cost-tracking/src/metering.rs
pub struct MeteringService {
    cost_trackers: Arc<RwLock<HashMap<String, Arc<CostTracker>>>>,
    billing_client: Arc<BillingClient>,
}

impl MeteringService {
    pub async fn start_metering(
        &self,
        job_id: String,
        cost_rate: CostRate,
    ) -> Result<Arc<CostTracker>> {
        let tracker = Arc::new(CostTracker::new(job_id.clone(), cost_rate));
        tracker.start_tracking().await?;
        
        self.cost_trackers.write().await.insert(job_id, tracker.clone());
        
        Ok(tracker)
    }
    
    pub async fn stop_metering(&self, job_id: &str) -> Result<CostBreakdown> {
        let tracker = self.cost_trackers
            .write()
            .await
            .remove(job_id)
            .ok_or_else(|| anyhow!("Tracker not found"))?;
        
        let final_cost = tracker.get_cost_breakdown().await;
        
        // Final cost report to Solana
        self.report_final_cost(job_id, &final_cost).await?;
        
        Ok(final_cost)
    }
    
    async fn report_final_cost(
        &self,
        job_id: &str,
        cost: &CostBreakdown,
    ) -> Result<()> {
        // Update Solana escrow with final cost
        self.billing_client
            .update_escrow_cost(job_id, cost.total_cost as u64)
            .await?;
        
        Ok(())
    }
}
```

### Billing Generation

```rust
// cost-tracking/src/billing.rs
pub struct BillingService {
    attributions: Arc<AttributionManager>,
    solana_client: Arc<SolanaClient>,
}

impl BillingService {
    pub async fn generate_invoice(
        &self,
        user_id: &str,
        period: TimePeriod,
    ) -> Result<Invoice> {
        // Get all costs for user in period
        let costs = self.attributions
            .get_user_costs(user_id, period.start, period.end)
            .await;
        
        // Group by project/cost center
        let grouped = self.group_costs(&costs);
        
        // Generate invoice
        let invoice = Invoice {
            user_id: user_id.to_string(),
            period,
            line_items: grouped,
            total: costs.iter().map(|c| c.cost_breakdown.total_cost).sum(),
            currency: "SOL".to_string(),
            status: InvoiceStatus::Pending,
        };
        
        // Store on Solana
        self.store_invoice_on_solana(&invoice).await?;
        
        Ok(invoice)
    }
    
    fn group_costs(&self, costs: &[CostAttribution]) -> Vec<InvoiceLineItem> {
        // Group by project_id or cost_center
        // Return line items with subtotals
        vec![] // Implementation
    }
}

#[derive(Clone, Debug)]
pub struct Invoice {
    pub invoice_id: String,
    pub user_id: String,
    pub period: TimePeriod,
    pub line_items: Vec<InvoiceLineItem>,
    pub total: f64,
    pub currency: String,
    pub status: InvoiceStatus,
    pub created_at: i64,
}

#[derive(Clone, Debug)]
pub struct InvoiceLineItem {
    pub description: String,
    pub quantity: f64,
    pub unit_price: f64,
    pub total: f64,
    pub project_id: Option<String>,
    pub cost_center: Option<String>,
}
```

---

## Payment Reconciliation

### Reconciliation Service

```rust
// cost-tracking/src/reconciliation.rs
pub struct ReconciliationService {
    solana_client: Arc<SolanaClient>,
    cost_trackers: Arc<RwLock<HashMap<String, CostBreakdown>>>,
}

impl ReconciliationService {
    pub async fn reconcile_payment(
        &self,
        job_id: &str,
    ) -> Result<ReconciliationResult> {
        // 1. Get estimated cost from Solana
        let estimated = self.solana_client
            .get_estimated_cost(job_id)
            .await?;
        
        // 2. Get actual cost from tracking
        let actual = self.cost_trackers
            .read()
            .await
            .get(job_id)
            .cloned()
            .ok_or_else(|| anyhow!("Cost not found"))?;
        
        // 3. Get escrow amount
        let escrow = self.solana_client
            .get_escrow_amount(job_id)
            .await?;
        
        // 4. Calculate reconciliation
        let variance = actual.total_cost - estimated.total_cost as f64;
        let variance_percent = (variance / estimated.total_cost as f64) * 100.0;
        
        let result = ReconciliationResult {
            job_id: job_id.to_string(),
            estimated_cost: estimated.total_cost as f64,
            actual_cost: actual.total_cost,
            variance,
            variance_percent,
            escrow_amount: escrow as f64,
            refund_amount: if actual.total_cost < escrow as f64 {
                escrow as f64 - actual.total_cost
            } else {
                0.0
            },
            status: if actual.total_cost <= escrow as f64 {
                ReconciliationStatus::Success
            } else {
                ReconciliationStatus::CostExceeded
            },
        };
        
        // 5. Handle reconciliation
        match result.status {
            ReconciliationStatus::Success => {
                // Release payment
                self.solana_client
                    .release_payment(job_id, actual.total_cost as u64)
                    .await?;
                
                // Refund excess if any
                if result.refund_amount > 0.0 {
                    self.solana_client
                        .refund_excess(job_id, result.refund_amount as u64)
                        .await?;
                }
            }
            ReconciliationStatus::CostExceeded => {
                // Handle cost overrun
                self.handle_cost_overrun(job_id, &result).await?;
            }
        }
        
        Ok(result)
    }
    
    async fn handle_cost_overrun(
        &self,
        job_id: &str,
        result: &ReconciliationResult,
    ) -> Result<()> {
        // Options:
        // 1. Charge additional payment
        // 2. Cancel job and refund
        // 3. Partial payment (pay what's in escrow)
        
        // For now, cancel and refund
        self.solana_client
            .cancel_job(job_id)
            .await?;
        
        self.solana_client
            .refund_payment(job_id)
            .await?;
        
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct ReconciliationResult {
    pub job_id: String,
    pub estimated_cost: f64,
    pub actual_cost: f64,
    pub variance: f64,
    pub variance_percent: f64,
    pub escrow_amount: f64,
    pub refund_amount: f64,
    pub status: ReconciliationStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReconciliationStatus {
    Success,
    CostExceeded,
    InsufficientEscrow,
}
```

---

## Cost Allocation

### Multi-Tenant Cost Allocation

```rust
// cost-tracking/src/allocation.rs
#[derive(Clone, Debug)]
pub struct CostAllocation {
    pub allocation_id: String,
    pub job_id: String,
    pub user_id: String,
    pub project_id: Option<String>,
    pub cost_center: Option<String>,
    pub allocated_cost: f64,
    pub allocation_method: AllocationMethod,
    pub metadata: HashMap<String, String>,
}

#[derive(Clone, Debug)]
pub enum AllocationMethod {
    Direct,           // Direct cost attribution
    Proportional,     // Proportional allocation
    Fixed,            // Fixed allocation
    UsageBased,       // Based on usage metrics
}

pub struct AllocationService {
    allocations: Arc<RwLock<Vec<CostAllocation>>>,
}

impl AllocationService {
    pub async fn allocate_cost(
        &self,
        job_id: &str,
        cost: CostBreakdown,
        allocation_rules: Vec<AllocationRule>,
    ) -> Result<Vec<CostAllocation>> {
        let mut allocations = Vec::new();
        
        for rule in allocation_rules {
            let allocated_cost = match rule.method {
                AllocationMethod::Direct => cost.total_cost,
                AllocationMethod::Proportional => {
                    cost.total_cost * rule.proportion.unwrap_or(1.0)
                }
                AllocationMethod::Fixed => rule.fixed_amount.unwrap_or(0.0),
                AllocationMethod::UsageBased => {
                    self.calculate_usage_based_cost(&cost, &rule).await?
                }
            };
            
            let allocation = CostAllocation {
                allocation_id: generate_id(),
                job_id: job_id.to_string(),
                user_id: rule.user_id,
                project_id: rule.project_id,
                cost_center: rule.cost_center,
                allocated_cost,
                allocation_method: rule.method,
                metadata: rule.metadata,
            };
            
            allocations.push(allocation);
        }
        
        // Store allocations
        self.allocations.write().await.extend(allocations.clone());
        
        // Store on Solana
        self.store_allocations_on_solana(&allocations).await?;
        
        Ok(allocations)
    }
}
```

---

## Implementation

### Project Structure

```
cost-tracking/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── models.rs              # Cost models
│   ├── tracker.rs             # Cost tracker
│   ├── budget.rs              # Budget management
│   ├── attribution.rs         # Cost attribution
│   ├── metering.rs            # Metering service
│   ├── billing.rs             # Billing generation
│   ├── reconciliation.rs     # Payment reconciliation
│   ├── allocation.rs          # Cost allocation
│   ├── cloudrun/
│   │   └── collector.ts      # Cloud Run cost collection
│   └── solana/
│       └── client.rs         # Solana integration
├── Dockerfile
└── README.md
```

### Dependencies

```toml
# cost-tracking/Cargo.toml
[package]
name = "cost-tracking"
version = "0.1.0"

[dependencies]
tokio = { version = "1.0", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
anyhow = "1.0"
anchor-client = "0.28"
solana-client = "1.18"
reqwest = { version = "0.11", features = ["json"] }
```

---

## Monitoring & Reporting

### Cost Dashboard

```typescript
// cost-tracking/src/dashboard.ts
export class CostDashboard {
    async getUserCostSummary(userId: string, period: TimePeriod) {
        return {
            total_cost: await this.getTotalCost(userId, period),
            cost_by_project: await this.getCostByProject(userId, period),
            cost_by_service: await this.getCostByService(userId, period),
            cost_trend: await this.getCostTrend(userId, period),
            budget_status: await this.getBudgetStatus(userId),
        };
    }
    
    async getCostReport(userId: string, period: TimePeriod): Promise<CostReport> {
        const costs = await this.getAllCosts(userId, period);
        
        return {
            period,
            total_cost: costs.reduce((sum, c) => sum + c.total_cost, 0),
            breakdown: {
                compute: costs.reduce((sum, c) => sum + c.compute_cost, 0),
                memory: costs.reduce((sum, c) => sum + c.memory_cost, 0),
                storage: costs.reduce((sum, c) => sum + c.storage_cost, 0),
                network: costs.reduce((sum, c) => sum + c.network_cost, 0),
            },
            top_projects: this.getTopProjects(costs),
            cost_alerts: await this.getCostAlerts(userId),
        };
    }
}
```

### Cost Alerts

```rust
// cost-tracking/src/alerts.rs
pub struct CostAlertService {
    alert_rules: Arc<RwLock<Vec<AlertRule>>>,
}

impl CostAlertService {
    pub async fn check_alerts(&self, user_id: &str) -> Result<Vec<Alert>> {
        let mut alerts = Vec::new();
        
        for rule in self.alert_rules.read().await.iter() {
            if rule.user_id == user_id || rule.user_id == "*" {
                if let Some(alert) = self.evaluate_rule(rule).await? {
                    alerts.push(alert);
                }
            }
        }
        
        Ok(alerts)
    }
    
    async fn evaluate_rule(&self, rule: &AlertRule) -> Result<Option<Alert>> {
        match rule.condition {
            AlertCondition::BudgetExceeded { threshold } => {
                let cost = self.get_current_cost(&rule.user_id).await?;
                if cost >= threshold {
                    return Ok(Some(Alert {
                        user_id: rule.user_id.clone(),
                        severity: AlertSeverity::Critical,
                        message: format!("Budget exceeded: ${:.2}", cost),
                    }));
                }
            }
            AlertCondition::CostSpike { percent_increase } => {
                // Check for sudden cost increases
            }
        }
        
        Ok(None)
    }
}
```

---

## Conclusion

This payment and cost coordination system ensures:

1. **User Accountability**: All costs are tracked and attributed to users
2. **Transparency**: Real-time cost tracking and reporting
3. **Trustless Payments**: Solana escrow ensures secure payment handling
4. **Cost Control**: Budget limits and alerts prevent unexpected costs
5. **Accurate Billing**: Precise cost metering and reconciliation
6. **Multi-Tenant Support**: Cost allocation for teams and projects

The system provides a complete solution for managing costs in a decentralized compute cluster while maintaining user accountability and transparent billing.

