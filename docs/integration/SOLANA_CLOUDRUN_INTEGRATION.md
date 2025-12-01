# Solana-Cloud Run Seamless Integration

## Overview

This document outlines a seamless integration architecture between the **Solana-based decentralized compute cluster** and **Google Cloud Run**, enabling hybrid deployments that combine the benefits of blockchain orchestration with serverless container hosting.

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [Integration Patterns](#integration-patterns)
3. [Service Registration & Discovery](#service-registration--discovery)
4. [Job Execution Flow](#job-execution-flow)
5. [Event-Driven Coordination](#event-driven-coordination)
6. [Payment Integration](#payment-integration)
7. [Cloud Run Service Adapter](#cloud-run-service-adapter)
8. [Implementation](#implementation)
9. [Deployment](#deployment)
10. [Monitoring & Observability](#monitoring--observability)

---

## Architecture Overview

### Hybrid Architecture

```
┌─────────────────────────────────────────────────────────────┐
│         Solana Blockchain (On-Chain Orchestration)           │
│  - Job Matching                                              │
│  - Payment Escrow                                            │
│  - Service Registry                                          │
│  - State Management                                          │
└──────────────────────┬───────────────────────────────────────┘
                       │
                       │ WebSocket / HTTP Events
                       │
┌──────────────────────▼───────────────────────────────────────┐
│         Cloud Run Service Adapter (Bridge Layer)             │
│  - Solana Event Listener                                     │
│  - Cloud Run Service Manager                                 │
│  - Status Synchronization                                    │
│  - Payment Processing                                         │
└──────────────────────┬───────────────────────────────────────┘
                       │
                       │ Cloud Run API
                       │
┌──────────────────────▼───────────────────────────────────────┐
│         Google Cloud Run (Serverless Containers)            │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │  ComfyUI      │  │ AIDreamBees │  │  Coordinator │      │
│  │  Service      │  │  Service    │  │  Service     │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
```

### Key Components

1. **Solana Program**: On-chain orchestration, job matching, payment escrow
2. **Cloud Run Service Adapter**: Bridge between Solana and Cloud Run
3. **Cloud Run Services**: ComfyUI, AIDreamBees, and Coordinator services
4. **Event System**: Real-time coordination via WebSockets and Pub/Sub

---

## Integration Patterns

### Pattern 1: Event-Driven Integration (Recommended)

Cloud Run services listen to Solana events and respond automatically:

```rust
// cloud-run-adapter/src/event_listener.rs
pub struct SolanaEventListener {
    solana_client: Arc<SolanaClient>,
    cloud_run_manager: Arc<CloudRunManager>,
    pubsub_client: Arc<PubSubClient>,
}

impl SolanaEventListener {
    pub async fn listen_for_jobs(&self) -> Result<()> {
        // Subscribe to Solana program events
        let subscription = self.solana_client
            .subscribe_to_events("JobMatched")
            .await?;
        
        while let Some(event) = subscription.next().await {
            match event {
                SolanaEvent::JobMatched { job_id, provider, workflow } => {
                    // Trigger Cloud Run service
                    self.trigger_cloud_run_job(job_id, workflow).await?;
                }
                SolanaEvent::JobCancelled { job_id } => {
                    // Cancel Cloud Run job
                    self.cancel_cloud_run_job(job_id).await?;
                }
                _ => {}
            }
        }
        
        Ok(())
    }
    
    async fn trigger_cloud_run_job(
        &self,
        job_id: String,
        workflow: WorkflowData,
    ) -> Result<()> {
        // 1. Determine which Cloud Run service to use
        let service = self.select_cloud_run_service(&workflow).await?;
        
        // 2. Invoke Cloud Run service via HTTP
        let response = reqwest::Client::new()
            .post(&format!("{}/execute", service.url))
            .json(&json!({
                "job_id": job_id,
                "workflow": workflow,
            }))
            .send()
            .await?;
        
        // 3. Update job status on Solana
        self.solana_client
            .update_job_status(job_id, JobStatus::Running)
            .await?;
        
        Ok(())
    }
}
```

### Pattern 2: Polling-Based Integration

Cloud Run services poll Solana for new jobs:

```typescript
// cloud-run-adapter/src/polling_service.ts
export class SolanaPollingService {
    private solanaClient: SolanaClient;
    private cloudRunManager: CloudRunManager;
    private pollInterval: number = 5000; // 5 seconds
    
    async startPolling() {
        setInterval(async () => {
            try {
                const pendingJobs = await this.solanaClient.getPendingJobs();
                
                for (const job of pendingJobs) {
                    if (job.provider === this.getCloudRunProviderId()) {
                        await this.executeJob(job);
                    }
                }
            } catch (error) {
                console.error('Polling error:', error);
            }
        }, this.pollInterval);
    }
    
    private async executeJob(job: Job) {
        // Invoke Cloud Run service
        const service = await this.cloudRunManager.getService('comfyui');
        await service.invoke({
            path: '/execute',
            method: 'POST',
            body: {
                job_id: job.id,
                workflow: job.workflow,
            },
        });
    }
}
```

### Pattern 3: Webhook-Based Integration

Cloud Run services expose webhooks that Solana triggers:

```rust
// cloud-run-adapter/src/webhook_handler.rs
#[derive(Serialize, Deserialize)]
pub struct JobWebhook {
    pub job_id: String,
    pub workflow: WorkflowData,
    pub signature: String, // Solana transaction signature
}

pub struct WebhookHandler {
    solana_client: Arc<SolanaClient>,
    cloud_run_manager: Arc<CloudRunManager>,
}

impl WebhookHandler {
    pub async fn handle_job_webhook(&self, webhook: JobWebhook) -> Result<()> {
        // 1. Verify webhook signature from Solana
        self.verify_webhook_signature(&webhook).await?;
        
        // 2. Get Cloud Run service endpoint
        let service = self.cloud_run_manager
            .get_service_for_job(&webhook.workflow)
            .await?;
        
        // 3. Forward to Cloud Run service
        reqwest::Client::new()
            .post(&format!("{}/execute", service.url))
            .json(&webhook)
            .send()
            .await?;
        
        Ok(())
    }
    
    async fn verify_webhook_signature(&self, webhook: &JobWebhook) -> Result<()> {
        // Verify signature on Solana
        let tx = self.solana_client
            .get_transaction(&webhook.signature)
            .await?;
        
        // Verify transaction contains job matching
        // ... verification logic
        
        Ok(())
    }
}
```

---

## Service Registration & Discovery

### On-Chain Service Registry

Services register themselves on Solana with Cloud Run endpoints:

```rust
// solana-program/src/service_registry.rs
#[account]
pub struct CloudRunServiceRegistry {
    pub service_id: String,
    pub service_type: ServiceType,
    pub cloud_run_url: String,  // Cloud Run service URL
    pub region: String,          // GCP region
    pub capabilities: Vec<String>,
    pub provider_pubkey: Pubkey,
    pub registered_at: i64,
    pub last_heartbeat: i64,
    pub status: ServiceStatus,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub enum ServiceType {
    ComfyUI,
    AIDreamBees,
    Coordinator,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub enum ServiceStatus {
    Active,
    Inactive,
    Degraded,
}

// Register Cloud Run service
pub fn register_cloud_run_service(
    ctx: Context<RegisterService>,
    service_type: ServiceType,
    cloud_run_url: String,
    region: String,
    capabilities: Vec<String>,
) -> Result<()> {
    let service = &mut ctx.accounts.service_registry;
    service.service_type = service_type;
    service.cloud_run_url = cloud_run_url;
    service.region = region;
    service.capabilities = capabilities;
    service.provider_pubkey = ctx.accounts.provider.key();
    service.registered_at = Clock::get()?.unix_timestamp;
    service.last_heartbeat = Clock::get()?.unix_timestamp;
    service.status = ServiceStatus::Active;
    Ok(())
}

// Heartbeat to keep service active
pub fn heartbeat(
    ctx: Context<Heartbeat>,
) -> Result<()> {
    let service = &mut ctx.accounts.service_registry;
    service.last_heartbeat = Clock::get()?.unix_timestamp;
    Ok(())
}
```

### Cloud Run Service Registration

Services automatically register when deployed:

```typescript
// cloud-run-adapter/src/service_registration.ts
export class CloudRunServiceRegistration {
    private solanaClient: SolanaClient;
    private cloudRunManager: CloudRunManager;
    
    async registerService(serviceType: ServiceType) {
        // 1. Get Cloud Run service URL
        const service = await this.cloudRunManager.getService(serviceType);
        const url = service.url;
        const region = service.region;
        
        // 2. Get capabilities
        const capabilities = await this.getCapabilities(serviceType);
        
        // 3. Register on Solana
        await this.solanaClient.registerService({
            service_type: serviceType,
            cloud_run_url: url,
            region: region,
            capabilities: capabilities,
        });
        
        // 4. Start heartbeat
        this.startHeartbeat(serviceType);
    }
    
    private startHeartbeat(serviceType: ServiceType) {
        setInterval(async () => {
            try {
                await this.solanaClient.sendHeartbeat(serviceType);
            } catch (error) {
                console.error('Heartbeat failed:', error);
            }
        }, 30000); // Every 30 seconds
    }
    
    private async getCapabilities(serviceType: ServiceType): Promise<string[]> {
        switch (serviceType) {
            case ServiceType.ComfyUI:
                return ['image-generation', 'workflow-execution', 'stable-diffusion'];
            case ServiceType.AIDreamBees:
                return ['workflow-management', 'user-interface', 'api-server'];
            case ServiceType.Coordinator:
                return ['model-resolution', 'ipfs-upload', 'metadata-extraction'];
        }
    }
}
```

### Service Discovery

Clients discover Cloud Run services via Solana:

```python
# client-sdk/python/solana_inference/service_discovery.py
class ServiceDiscovery:
    def __init__(self, solana_client: SolanaClient):
        self.solana_client = solana_client
    
    async def find_cloud_run_services(
        self,
        service_type: ServiceType,
        region: Optional[str] = None
    ) -> List[CloudRunService]:
        """Find available Cloud Run services"""
        # Query Solana for registered services
        services = await self.solana_client.query(
            "CloudRunServiceRegistry",
            filters={
                "service_type": service_type,
                "status": "Active",
            }
        )
        
        # Filter by region if specified
        if region:
            services = [s for s in services if s.region == region]
        
        # Sort by last heartbeat (most recent first)
        services.sort(key=lambda s: s.last_heartbeat, reverse=True)
        
        return services
    
    async def select_best_service(
        self,
        service_type: ServiceType,
        requirements: ServiceRequirements,
    ) -> CloudRunService:
        """Select best service based on requirements"""
        services = await self.find_cloud_run_services(service_type)
        
        # Filter by capabilities
        services = [
            s for s in services
            if all(cap in s.capabilities for cap in requirements.capabilities)
        ]
        
        if not services:
            raise NoServiceAvailableError()
        
        # Select service with best metrics
        # (could consider latency, availability, etc.)
        return services[0]
```

---

## Job Execution Flow

### Complete Flow: Solana → Cloud Run → Solana

```
1. Client submits job to Solana
   ↓
2. Solana program matches job to Cloud Run service
   ↓
3. Cloud Run Service Adapter receives event
   ↓
4. Adapter invokes Cloud Run service
   ↓
5. Cloud Run service executes workflow
   ↓
6. Service reports status back to Solana
   ↓
7. Solana releases payment on completion
```

### Implementation

```rust
// cloud-run-adapter/src/job_executor.rs
pub struct JobExecutor {
    solana_client: Arc<SolanaClient>,
    cloud_run_manager: Arc<CloudRunManager>,
    pubsub_client: Arc<PubSubClient>,
}

impl JobExecutor {
    pub async fn execute_job(&self, job: InferenceJob) -> Result<JobResult> {
        // 1. Get Cloud Run service for this job
        let service = self.select_service(&job).await?;
        
        // 2. Update job status on Solana
        self.solana_client
            .update_job_status(&job.id, JobStatus::Running)
            .await?;
        
        // 3. Invoke Cloud Run service
        let response = self.invoke_cloud_run_service(&service, &job).await?;
        
        // 4. Monitor execution
        let result = self.monitor_execution(&job.id, response.execution_id).await?;
        
        // 5. Update job status on Solana
        self.solana_client
            .update_job_status(&job.id, JobStatus::Completed)
            .await?;
        
        // 6. Release payment
        self.solana_client
            .release_payment(&job.id)
            .await?;
        
        Ok(result)
    }
    
    async fn invoke_cloud_run_service(
        &self,
        service: &CloudRunService,
        job: &InferenceJob,
    ) -> Result<ExecutionResponse> {
        let client = reqwest::Client::new();
        let response = client
            .post(&format!("{}/api/v1/execute", service.url))
            .json(&json!({
                "job_id": job.id,
                "workflow": job.workflow,
                "model": job.model,
                "input": job.input,
            }))
            .header("Authorization", format!("Bearer {}", service.auth_token))
            .send()
            .await?;
        
        let execution: ExecutionResponse = response.json().await?;
        Ok(execution)
    }
    
    async fn monitor_execution(
        &self,
        job_id: &str,
        execution_id: String,
    ) -> Result<JobResult> {
        // Poll Cloud Run service for status
        loop {
            let status = self.get_execution_status(execution_id.clone()).await?;
            
            match status.state {
                ExecutionState::Running => {
                    // Update progress on Solana
                    self.solana_client
                        .update_job_progress(job_id, status.progress)
                        .await?;
                    
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
                ExecutionState::Completed => {
                    return Ok(JobResult {
                        job_id: job_id.to_string(),
                        output: status.output,
                        metadata: status.metadata,
                    });
                }
                ExecutionState::Failed => {
                    return Err(anyhow!("Execution failed: {}", status.error));
                }
            }
        }
    }
}
```

---

## Event-Driven Coordination

### Pub/Sub Integration

Use Google Cloud Pub/Sub for event coordination:

```typescript
// cloud-run-adapter/src/pubsub_coordinator.ts
import { PubSub } from '@google-cloud/pubsub';

export class PubSubCoordinator {
    private pubsub: PubSub;
    private solanaClient: SolanaClient;
    
    constructor() {
        this.pubsub = new PubSub();
    }
    
    async setupEventSubscriptions() {
        // Subscribe to Solana events
        const solanaTopic = this.pubsub.topic('solana-events');
        const subscription = solanaTopic.subscription('cloud-run-adapter');
        
        subscription.on('message', async (message) => {
            const event = JSON.parse(message.data.toString());
            
            switch (event.type) {
                case 'JobMatched':
                    await this.handleJobMatched(event);
                    break;
                case 'JobCancelled':
                    await this.handleJobCancelled(event);
                    break;
                case 'PaymentReleased':
                    await this.handlePaymentReleased(event);
                    break;
            }
            
            message.ack();
        });
    }
    
    private async handleJobMatched(event: JobMatchedEvent) {
        // Publish to Cloud Run service topic
        const topic = this.pubsub.topic('cloud-run-jobs');
        await topic.publishMessage({
            json: {
                job_id: event.job_id,
                workflow: event.workflow,
                service_type: event.service_type,
            },
        });
    }
}
```

### WebSocket Integration

Real-time coordination via WebSockets:

```rust
// cloud-run-adapter/src/websocket_coordinator.rs
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub struct WebSocketCoordinator {
    solana_ws_url: String,
    cloud_run_manager: Arc<CloudRunManager>,
}

impl WebSocketCoordinator {
    pub async fn connect(&self) -> Result<()> {
        let (ws_stream, _) = connect_async(&self.solana_ws_url).await?;
        let (_, mut read) = ws_stream.split();
        
        while let Some(msg) = read.next().await {
            match msg? {
                Message::Text(text) => {
                    let event: SolanaEvent = serde_json::from_str(&text)?;
                    self.handle_event(event).await?;
                }
                _ => {}
            }
        }
        
        Ok(())
    }
    
    async fn handle_event(&self, event: SolanaEvent) -> Result<()> {
        match event {
            SolanaEvent::JobMatched { job_id, workflow, .. } => {
                // Forward to Cloud Run service
                self.forward_to_cloud_run(job_id, workflow).await?;
            }
            _ => {}
        }
        Ok(())
    }
}
```

---

## Payment Integration

### Payment Flow

```
1. Client deposits payment to Solana escrow
   ↓
2. Job matched to Cloud Run service
   ↓
3. Cloud Run service executes job
   ↓
4. Service reports completion to Solana
   ↓
5. Solana releases payment to provider
```

### Implementation

```rust
// cloud-run-adapter/src/payment_handler.rs
pub struct PaymentHandler {
    solana_client: Arc<SolanaClient>,
}

impl PaymentHandler {
    pub async fn handle_payment_release(&self, job_id: &str) -> Result<()> {
        // 1. Verify job completion
        let job = self.solana_client.get_job(job_id).await?;
        
        if job.status != JobStatus::Completed {
            return Err(anyhow!("Job not completed"));
        }
        
        // 2. Verify Cloud Run service reported completion
        let service_report = self.verify_service_report(job_id).await?;
        
        if !service_report.verified {
            return Err(anyhow!("Service report not verified"));
        }
        
        // 3. Release payment on Solana
        self.solana_client
            .release_payment(job_id)
            .await?;
        
        Ok(())
    }
    
    async fn verify_service_report(&self, job_id: &str) -> Result<ServiceReport> {
        // Verify service report signature
        // Check execution logs
        // Validate output
        
        Ok(ServiceReport {
            verified: true,
            execution_time: Duration::from_secs(10),
            output_cid: "Qm...".to_string(),
        })
    }
}
```

---

## Cloud Run Service Adapter

### Complete Adapter Implementation

```typescript
// cloud-run-adapter/src/adapter.ts
export class CloudRunServiceAdapter {
    private solanaClient: SolanaClient;
    private cloudRunManager: CloudRunManager;
    private pubsubCoordinator: PubSubCoordinator;
    private serviceRegistry: ServiceRegistry;
    
    async initialize() {
        // 1. Connect to Solana
        await this.solanaClient.connect();
        
        // 2. Setup Pub/Sub subscriptions
        await this.pubsubCoordinator.setupEventSubscriptions();
        
        // 3. Register Cloud Run services
        await this.registerServices();
        
        // 4. Start heartbeat
        this.startHeartbeat();
    }
    
    private async registerServices() {
        const services = await this.cloudRunManager.listServices();
        
        for (const service of services) {
            await this.serviceRegistry.register({
                service_type: service.type,
                cloud_run_url: service.url,
                region: service.region,
                capabilities: service.capabilities,
            });
        }
    }
    
    private startHeartbeat() {
        setInterval(async () => {
            await this.serviceRegistry.sendHeartbeat();
        }, 30000);
    }
    
    async handleJobMatched(event: JobMatchedEvent) {
        // 1. Select Cloud Run service
        const service = await this.serviceRegistry.selectService(
            event.service_type,
            event.requirements
        );
        
        // 2. Invoke Cloud Run service
        const execution = await this.cloudRunManager.invokeService(
            service,
            {
                job_id: event.job_id,
                workflow: event.workflow,
            }
        );
        
        // 3. Monitor execution
        this.monitorExecution(event.job_id, execution.id);
    }
    
    private async monitorExecution(jobId: string, executionId: string) {
        // Poll for status updates
        // Update Solana with progress
        // Handle completion/failure
    }
}
```

---

## Implementation

### Project Structure

```
cloud-run-adapter/
├── package.json
├── tsconfig.json
├── src/
│   ├── index.ts                 # Main entry point
│   ├── adapter.ts               # Main adapter class
│   ├── solana/
│   │   ├── client.ts            # Solana client
│   │   ├── event_listener.ts    # Event listener
│   │   └── service_registry.ts # Service registry
│   ├── cloudrun/
│   │   ├── manager.ts           # Cloud Run manager
│   │   ├── service_registration.ts
│   │   └── job_executor.ts
│   ├── pubsub/
│   │   └── coordinator.ts      # Pub/Sub coordinator
│   ├── payment/
│   │   └── handler.ts           # Payment handler
│   └── config.ts                # Configuration
├── Dockerfile
└── cloudbuild.yaml
```

### Dependencies

```json
{
  "dependencies": {
    "@solana/web3.js": "^1.87.0",
    "@google-cloud/run": "^0.3.0",
    "@google-cloud/pubsub": "^3.0.0",
    "@google-cloud/logging": "^10.0.0",
    "axios": "^1.6.0",
    "ws": "^8.14.0"
  }
}
```

### Cloud Run Service Implementation

```typescript
// cloud-run-services/comfyui/src/index.ts
import express from 'express';
import { CloudRunService } from './service';

const app = express();
app.use(express.json());

const service = new CloudRunService();

// Health check endpoint
app.get('/health', (req, res) => {
    res.json({ status: 'healthy' });
});

// Execute workflow endpoint
app.post('/api/v1/execute', async (req, res) => {
    const { job_id, workflow, model, input } = req.body;
    
    try {
        // Execute workflow
        const result = await service.executeWorkflow({
            job_id,
            workflow,
            model,
            input,
        });
        
        res.json({
            execution_id: result.execution_id,
            status: 'running',
        });
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Get execution status
app.get('/api/v1/executions/:id', async (req, res) => {
    const { id } = req.params;
    
    const status = await service.getExecutionStatus(id);
    res.json(status);
});

const port = process.env.PORT || 8080;
app.listen(port, () => {
    console.log(`ComfyUI Cloud Run service listening on port ${port}`);
});
```

---

## Deployment

> **Quick Start**: For step-by-step deployment instructions, see [Deploy to Cloud Run](../tasks/03-deploy/DEPLOY_TO_CLOUDRUN.md)

### Cloud Run Deployment

```yaml
# cloud-run-services/comfyui/cloudbuild.yaml
steps:
  # Build Docker image
  - name: 'gcr.io/cloud-builders/docker'
    args: ['build', '-t', 'gcr.io/$PROJECT_ID/comfyui', '.']
  
  # Push to Container Registry
  - name: 'gcr.io/cloud-builders/docker'
    args: ['push', 'gcr.io/$PROJECT_ID/comfyui']
  
  # Deploy to Cloud Run
  - name: 'gcr.io/google.com/cloudsdktool/cloud-sdk'
    entrypoint: gcloud
    args:
      - 'run'
      - 'deploy'
      - 'comfyui'
      - '--image=gcr.io/$PROJECT_ID/comfyui'
      - '--region=us-central1'
      - '--platform=managed'
      - '--allow-unauthenticated'
      - '--memory=8Gi'
      - '--cpu=4'
      - '--timeout=3600'
      - '--max-instances=10'
      - '--min-instances=1'
      - '--set-env-vars=COMFYUI_PORT=8080'

images:
  - 'gcr.io/$PROJECT_ID/comfyui'
```

### Adapter Deployment

```yaml
# cloud-run-adapter/cloudbuild.yaml
steps:
  - name: 'gcr.io/cloud-builders/docker'
    args: ['build', '-t', 'gcr.io/$PROJECT_ID/cloud-run-adapter', '.']
  
  - name: 'gcr.io/cloud-builders/docker'
    args: ['push', 'gcr.io/$PROJECT_ID/cloud-run-adapter']
  
  - name: 'gcr.io/google.com/cloudsdktool/cloud-sdk'
    entrypoint: gcloud
    args:
      - 'run'
      - 'deploy'
      - 'cloud-run-adapter'
      - '--image=gcr.io/$PROJECT_ID/cloud-run-adapter'
      - '--region=us-central1'
      - '--platform=managed'
      - '--memory=2Gi'
      - '--cpu=2'
      - '--set-env-vars=SOLANA_RPC_URL=${_SOLANA_RPC_URL}'
      - '--set-secrets=SOLANA_WALLET_KEY=wallet-key:latest'
```

### Terraform Configuration

```hcl
# terraform/cloud-run.tf
resource "google_cloud_run_service" "comfyui" {
  name     = "comfyui"
  location = "us-central1"

  template {
    spec {
      containers {
        image = "gcr.io/${var.project_id}/comfyui"
        
        resources {
          limits = {
            cpu    = "4"
            memory = "8Gi"
          }
        }
        
        env {
          name  = "COMFYUI_PORT"
          value = "8080"
        }
      }
    }
  }

  traffic {
    percent         = 100
    latest_revision = true
  }
}

resource "google_cloud_run_service" "adapter" {
  name     = "cloud-run-adapter"
  location = "us-central1"

  template {
    spec {
      containers {
        image = "gcr.io/${var.project_id}/cloud-run-adapter"
        
        env {
          name  = "SOLANA_RPC_URL"
          value = var.solana_rpc_url
        }
      }
    }
  }
}
```

---

## Monitoring & Observability

### Cloud Logging Integration

```typescript
// cloud-run-adapter/src/logging.ts
import { Logging } from '@google-cloud/logging';

export class CloudLogging {
    private logging: Logging;
    
    constructor() {
        this.logging = new Logging();
    }
    
    async logJobExecution(jobId: string, status: string, metadata: any) {
        const log = this.logging.log('job-executions');
        
        const entry = log.entry({
            resource: {
                type: 'cloud_run_revision',
                labels: {
                    service_name: 'cloud-run-adapter',
                },
            },
            severity: 'INFO',
        }, {
            job_id: jobId,
            status: status,
            metadata: metadata,
            timestamp: new Date().toISOString(),
        });
        
        await log.write(entry);
    }
}
```

### Metrics Collection

```typescript
// cloud-run-adapter/src/metrics.ts
export class MetricsCollector {
    async collectMetrics() {
        return {
            active_jobs: await this.getActiveJobCount(),
            completed_jobs: await this.getCompletedJobCount(),
            failed_jobs: await this.getFailedJobCount(),
            average_execution_time: await this.getAverageExecutionTime(),
            cloud_run_services: await this.getServiceCount(),
        };
    }
}
```

---

## Conclusion

This integration architecture provides seamless coordination between Solana's decentralized orchestration and Google Cloud Run's serverless container platform. Key benefits:

1. **Hybrid Architecture**: Combines blockchain trust with cloud scalability
2. **Event-Driven**: Real-time coordination via Pub/Sub and WebSockets
3. **Automatic Scaling**: Cloud Run handles scaling automatically
4. **Cost Efficiency**: Pay only for actual execution time
5. **Reliability**: Cloud Run provides high availability and automatic recovery

The architecture enables:
- **ComfyUI** to run as serverless Cloud Run services
- **AIDreamBees** to provide whitelabel interfaces via Cloud Run
- **Coordinator** to handle model resolution on Cloud Run
- All services coordinated through Solana on-chain orchestration

This creates a powerful hybrid system that leverages the best of both decentralized and cloud-native architectures.

