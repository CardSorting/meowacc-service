# Container Orchestrator Architecture

## Overview

The Container Orchestrator is a core component of the decentralized compute cluster platform that manages the lifecycle of containerized services, specifically **ComfyUI** (inference engine) and **AIDreamBees** (whitelabel server). It provides intelligent scheduling, scaling, health monitoring, and integration with the Solana-based on-chain orchestration system.

> **Note**: For integration with Google Cloud Run, see [Solana-Cloud Run Integration](../integration/SOLANA_CLOUDRUN_INTEGRATION.md) which provides seamless coordination between Solana blockchain and Cloud Run serverless containers.

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [Core Components](#core-components)
3. [Service Definitions](#service-definitions)
4. [Orchestration Logic](#orchestration-logic)
5. [Integration with Provider Node](#integration-with-provider-node)
6. [On-Chain Integration](#on-chain-integration)
7. [Scaling & Resource Management](#scaling--resource-management)
8. [Health Monitoring](#health-monitoring)
9. [Implementation](#implementation)
10. [Deployment](#deployment)

---

## Architecture Overview

### System Architecture

```
┌─────────────────────────────────────────────────────────────┐
│         Container Orchestrator                              │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────────┐      ┌──────────────────┐            │
│  │  Orchestrator   │      │   Service        │            │
│  │  Core           │◄────►│   Registry      │            │
│  └──────────────────┘      └──────────────────┘            │
│         │                            │                       │
│         │                            │                       │
│         ▼                            ▼                       │
│  ┌──────────────────────────────────────────┐              │
│  │      Container Runtime Manager           │              │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐ │
│  │  │ ComfyUI     │  │ AIDreamBees  │  │ Workflow     │ │
│  │  │ Manager     │  │ Manager      │  │ Editor       │ │
│  │  │             │  │              │  │ Manager      │ │
│  │  │             │  │              │  │ (Optional)   │ │
│  │  └──────────────┘  └──────────────┘  └──────────────┘ │
│  └──────────────────────────────────────────┘              │
│         │                                                    │
│         ▼                                                    │
│  ┌──────────────────────────────────────────┐              │
│  │      Docker/Container Runtime           │              │
│  │  ┌──────────────┐  ┌──────────────┐      │              │
│  │  │ ComfyUI      │  │ AIDreamBees  │      │              │
│  │  │ Containers   │  │ Containers   │      │              │
│  │  └──────────────┘  └──────────────┘      │              │
│  └──────────────────────────────────────────┘              │
│                                                               │
│  ┌──────────────────────────────────────────┐              │
│  │      Frontend Deployment (Optional)      │              │
│  │  ┌──────────────┐                        │              │
│  │  │ Workflow     │                        │              │
│  │  │ Editor       │                        │              │
│  │  │ (CDN/Static)│                        │              │
│  │  └──────────────┘                        │              │
│  └──────────────────────────────────────────┘              │
│                                                               │
└─────────────────────────────────────────────────────────────┘
         │
         ▼
┌─────────────────────────────────────────────────────────────┐
│         Provider Node / Host System                         │
│  - GPU Resources                                            │
│  - Network                                                  │
│  - Storage Volumes                                          │
└─────────────────────────────────────────────────────────────┘
```

### Service Roles

1. **ComfyUI (Inference Engine)**
   - Primary AI inference execution engine
   - Handles workflow execution and image generation
   - GPU-intensive workloads
   - Stateless execution (can scale horizontally)

2. **AIDreamBees (Whitelabel Server)**
   - User-facing web application and API
   - Manages workflows, user accounts, generation history
   - Stateful service (requires database)
   - Lower resource requirements (CPU-focused)

3. **Workflow Editor (Optional - Whitelabel Frontend)**
   - Modern React-based node editor for ComfyUI workflows
   - Standalone frontend application (runs on separate subdomain)
   - Visual workflow builder with drag-and-drop interface
   - Communicates with AIDreamBees backend via REST API
   - Stateless frontend (can be deployed via CDN)

4. **Container Orchestrator**
   - Manages lifecycle of containerized services
   - Handles scaling, health checks, resource allocation
   - Integrates with Solana program for on-chain coordination
   - Provides service discovery and routing

---

## Core Components

### 1. Orchestrator Core

The main orchestrator service that coordinates all container operations:

```rust
// orchestrator/src/core.rs
use std::collections::HashMap;
use tokio::sync::RwLock;

pub struct ContainerOrchestrator {
    service_registry: Arc<RwLock<ServiceRegistry>>,
    container_manager: Arc<ContainerManager>,
    resource_allocator: Arc<ResourceAllocator>,
    health_monitor: Arc<HealthMonitor>,
    solana_client: Arc<SolanaClient>,
    config: OrchestratorConfig,
}

impl ContainerOrchestrator {
    pub async fn new(config: OrchestratorConfig) -> Result<Self> {
        let orchestrator = Self {
            service_registry: Arc::new(RwLock::new(ServiceRegistry::new())),
            container_manager: Arc::new(ContainerManager::new().await?),
            resource_allocator: Arc::new(ResourceAllocator::new()),
            health_monitor: Arc::new(HealthMonitor::new()),
            solana_client: Arc::new(SolanaClient::new(&config.solana_rpc_url).await?),
            config,
        };
        
        // Start background tasks
        orchestrator.start_background_tasks().await;
        
        Ok(orchestrator)
    }
    
    /// Start a service instance
    pub async fn start_service(
        &self,
        service_type: ServiceType,
        config: ServiceConfig,
    ) -> Result<ServiceInstance> {
        // 1. Check resource availability
        let resources = self.resource_allocator
            .allocate(&service_type, &config)
            .await?;
        
        // 2. Create container
        let container = self.container_manager
            .create_container(&service_type, &config, &resources)
            .await?;
        
        // 3. Start container
        container.start().await?;
        
        // 4. Register service
        let instance = ServiceInstance {
            id: generate_service_id(),
            service_type,
            container_id: container.id(),
            endpoint: container.endpoint(),
            status: ServiceStatus::Starting,
            resources,
            created_at: SystemTime::now(),
        };
        
        self.service_registry.write().await.register(instance.clone());
        
        // 5. Register on-chain
        self.register_service_on_chain(&instance).await?;
        
        // 6. Start health monitoring
        self.health_monitor.monitor(&instance).await;
        
        Ok(instance)
    }
    
    /// Stop a service instance
    pub async fn stop_service(&self, instance_id: &str) -> Result<()> {
        let instance = self.service_registry
            .write()
            .await
            .get(instance_id)
            .ok_or_else(|| anyhow!("Service not found"))?;
        
        // 1. Stop container
        self.container_manager.stop_container(&instance.container_id).await?;
        
        // 2. Release resources
        self.resource_allocator.release(&instance.resources).await?;
        
        // 3. Unregister from chain
        self.unregister_service_on_chain(&instance).await?;
        
        // 4. Remove from registry
        self.service_registry.write().await.unregister(instance_id);
        
        Ok(())
    }
    
    /// Scale service based on demand
    pub async fn scale_service(
        &self,
        service_type: ServiceType,
        target_replicas: u32,
    ) -> Result<()> {
        let current_replicas = self.service_registry
            .read()
            .await
            .count_by_type(&service_type);
        
        if target_replicas > current_replicas {
            // Scale up
            let to_create = target_replicas - current_replicas;
            for _ in 0..to_create {
                let config = self.get_default_config(&service_type);
                self.start_service(service_type.clone(), config).await?;
            }
        } else if target_replicas < current_replicas {
            // Scale down
            let to_remove = current_replicas - target_replicas;
            let instances = self.service_registry
                .read()
                .await
                .get_by_type(&service_type);
            
            // Remove least recently used instances
            let mut sorted = instances.clone();
            sorted.sort_by_key(|i| i.created_at);
            
            for instance in sorted.iter().take(to_remove as usize) {
                self.stop_service(&instance.id).await?;
            }
        }
        
        Ok(())
    }
}
```

### 2. Service Registry

Tracks all running service instances:

```rust
// orchestrator/src/registry.rs
pub struct ServiceRegistry {
    services: HashMap<String, ServiceInstance>,
    by_type: HashMap<ServiceType, Vec<String>>,
}

#[derive(Clone, Debug)]
pub struct ServiceInstance {
    pub id: String,
    pub service_type: ServiceType,
    pub container_id: String,
    pub endpoint: String,
    pub status: ServiceStatus,
    pub resources: ResourceAllocation,
    pub created_at: SystemTime,
    pub last_health_check: Option<SystemTime>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ServiceType {
    ComfyUI,
    AIDreamBees,
}

#[derive(Clone, Debug)]
pub enum ServiceStatus {
    Starting,
    Running,
    Degraded,
    Stopping,
    Stopped,
    Failed,
}

impl ServiceRegistry {
    pub fn new() -> Self {
        Self {
            services: HashMap::new(),
            by_type: HashMap::new(),
        }
    }
    
    pub fn register(&mut self, instance: ServiceInstance) {
        let id = instance.id.clone();
        let service_type = instance.service_type.clone();
        
        self.services.insert(id.clone(), instance);
        self.by_type
            .entry(service_type)
            .or_insert_with(Vec::new)
            .push(id);
    }
    
    pub fn get(&self, id: &str) -> Option<&ServiceInstance> {
        self.services.get(id)
    }
    
    pub fn get_by_type(&self, service_type: &ServiceType) -> Vec<ServiceInstance> {
        self.by_type
            .get(service_type)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.services.get(id).cloned())
                    .collect()
            })
            .unwrap_or_default()
    }
    
    pub fn count_by_type(&self, service_type: &ServiceType) -> u32 {
        self.by_type
            .get(service_type)
            .map(|ids| ids.len() as u32)
            .unwrap_or(0)
    }
}
```

### 3. Container Manager

Manages Docker container lifecycle:

```rust
// orchestrator/src/container.rs
use bollard::Docker;
use bollard::container::{Config, CreateContainerOptions};

pub struct ContainerManager {
    docker: Docker,
}

impl ContainerManager {
    pub async fn new() -> Result<Self> {
        let docker = Docker::connect_with_local_defaults()?;
        Ok(Self { docker })
    }
    
    pub async fn create_container(
        &self,
        service_type: &ServiceType,
        config: &ServiceConfig,
        resources: &ResourceAllocation,
    ) -> Result<Container> {
        let image = match service_type {
            ServiceType::ComfyUI => "comfyui:latest",
            ServiceType::AIDreamBees => "aidreambees:latest",
        };
        
        let container_config = Config {
            image: Some(image),
            env: Some(config.environment_vars.clone()),
            exposed_ports: Some(config.ports.clone()),
            host_config: Some(bollard::models::HostConfig {
                memory: Some(resources.memory_bytes),
                cpu_quota: Some(resources.cpu_quota),
                cpu_period: Some(resources.cpu_period),
                device_requests: resources.gpu_devices.clone(),
                binds: Some(resources.volume_mounts.clone()),
                network_mode: Some("compute_cluster_network".to_string()),
                restart_policy: Some(bollard::models::RestartPolicy {
                    name: Some(bollard::models::RestartPolicyNameEnum::UNLESS_STOPPED),
                    maximum_retry_count: None,
                }),
                ..Default::default()
            }),
            ..Default::default()
        };
        
        let options = CreateContainerOptions {
            name: format!("{}-{}", service_type, generate_id()),
        };
        
        let container_id = self.docker
            .create_container(Some(options), container_config)
            .await?
            .id;
        
        Ok(Container {
            id: container_id,
            service_type: service_type.clone(),
            docker: self.docker.clone(),
        })
    }
    
    pub async fn stop_container(&self, container_id: &str) -> Result<()> {
        self.docker
            .stop_container(container_id, None)
            .await?;
        Ok(())
    }
    
    pub async fn remove_container(&self, container_id: &str) -> Result<()> {
        self.docker
            .remove_container(container_id, None)
            .await?;
        Ok(())
    }
}

pub struct Container {
    id: String,
    service_type: ServiceType,
    docker: Docker,
}

impl Container {
    pub fn id(&self) -> &str {
        &self.id
    }
    
    pub async fn start(&self) -> Result<()> {
        self.docker.start_container::<String>(&self.id, None).await?;
        Ok(())
    }
    
    pub async fn stop(&self) -> Result<()> {
        self.docker.stop_container(&self.id, None).await?;
        Ok(())
    }
    
    pub fn endpoint(&self) -> String {
        // Determine endpoint based on service type and container ID
        match self.service_type {
            ServiceType::ComfyUI => format!("http://{}:8188", self.id[..12].to_string()),
            ServiceType::AIDreamBees => format!("http://{}:8000", self.id[..12].to_string()),
        }
    }
}
```

### 4. Resource Allocator

Manages resource allocation and availability:

```rust
// orchestrator/src/resources.rs
pub struct ResourceAllocator {
    available_resources: Arc<RwLock<SystemResources>>,
    allocations: Arc<RwLock<HashMap<String, ResourceAllocation>>>,
}

#[derive(Clone, Debug)]
pub struct SystemResources {
    pub total_memory: u64,
    pub available_memory: u64,
    pub total_cpu_cores: u32,
    pub available_cpu_cores: u32,
    pub gpu_devices: Vec<GpuDevice>,
    pub available_gpus: Vec<GpuDevice>,
}

#[derive(Clone, Debug)]
pub struct ResourceAllocation {
    pub memory_bytes: i64,
    pub cpu_quota: i64,
    pub cpu_period: i64,
    pub gpu_devices: Option<Vec<String>>,
    pub volume_mounts: Vec<String>,
}

impl ResourceAllocator {
    pub fn new() -> Self {
        Self {
            available_resources: Arc::new(RwLock::new(SystemResources::default())),
            allocations: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    pub async fn allocate(
        &self,
        service_type: &ServiceType,
        config: &ServiceConfig,
    ) -> Result<ResourceAllocation> {
        let mut resources = self.available_resources.write().await;
        
        // Determine resource requirements
        let requirements = match service_type {
            ServiceType::ComfyUI => ResourceAllocation {
                memory_bytes: 8 * 1024 * 1024 * 1024, // 8GB
                cpu_quota: 400000, // 4 CPU cores
                cpu_period: 100000,
                gpu_devices: Some(vec!["0".to_string()]), // GPU 0
                volume_mounts: vec![
                    "platform_models:/cache/models".to_string(),
                    "comfyui_output:/app/output".to_string(),
                ],
            },
            ServiceType::AIDreamBees => ResourceAllocation {
                memory_bytes: 2 * 1024 * 1024 * 1024, // 2GB
                cpu_quota: 200000, // 2 CPU cores
                cpu_period: 100000,
                gpu_devices: None,
                volume_mounts: vec![
                    "aidreambees_media:/app/media".to_string(),
                ],
            },
        };
        
        // Check availability
        if resources.available_memory < requirements.memory_bytes as u64 {
            return Err(anyhow!("Insufficient memory"));
        }
        
        if requirements.gpu_devices.is_some() && resources.available_gpus.is_empty() {
            return Err(anyhow!("No GPU available"));
        }
        
        // Allocate resources
        resources.available_memory -= requirements.memory_bytes as u64;
        if let Some(ref gpus) = requirements.gpu_devices {
            for gpu in gpus {
                resources.available_gpus.retain(|g| g.id != *gpu);
            }
        }
        
        Ok(requirements)
    }
    
    pub async fn release(&self, allocation: &ResourceAllocation) -> Result<()> {
        let mut resources = self.available_resources.write().await;
        
        resources.available_memory += allocation.memory_bytes as u64;
        
        if let Some(ref gpus) = allocation.gpu_devices {
            // Re-add GPUs to available pool
            // (Implementation depends on GPU device management)
        }
        
        Ok(())
    }
}
```

---

## Service Definitions

### ComfyUI Service Definition

```rust
// orchestrator/src/services/comfyui.rs
pub struct ComfyUIService {
    orchestrator: Arc<ContainerOrchestrator>,
}

impl ComfyUIService {
    pub fn new(orchestrator: Arc<ContainerOrchestrator>) -> Self {
        Self { orchestrator }
    }
    
    pub async fn start_instance(&self) -> Result<ServiceInstance> {
        let config = ServiceConfig {
            environment_vars: vec![
                "COMFYUI_PORT=8188".to_string(),
                "COMFYUI_HEADLESS=1".to_string(),
                format!("HUGGINGFACE_HUB_TOKEN={}", env::var("HUGGINGFACE_HUB_TOKEN")?),
            ],
            ports: vec![8188],
            health_check: HealthCheckConfig {
                endpoint: "/system_stats".to_string(),
                interval: Duration::from_secs(30),
                timeout: Duration::from_secs(10),
                retries: 3,
            },
        };
        
        self.orchestrator
            .start_service(ServiceType::ComfyUI, config)
            .await
    }
    
    pub async fn execute_workflow(
        &self,
        workflow: serde_json::Value,
    ) -> Result<serde_json::Value> {
        // Get available ComfyUI instance
        let instance = self.get_available_instance().await?;
        
        // Execute workflow via API
        let client = reqwest::Client::new();
        let response = client
            .post(&format!("{}/prompt", instance.endpoint))
            .json(&json!({ "prompt": workflow }))
            .send()
            .await?;
        
        let result: serde_json::Value = response.json().await?;
        Ok(result)
    }
    
    async fn get_available_instance(&self) -> Result<ServiceInstance> {
        let registry = self.orchestrator.service_registry.read().await;
        let instances = registry.get_by_type(&ServiceType::ComfyUI);
        
        // Find healthy instance
        instances
            .iter()
            .find(|i| i.status == ServiceStatus::Running)
            .cloned()
            .ok_or_else(|| anyhow!("No available ComfyUI instance"))
    }
}
```

### AIDreamBees Service Definition

```rust
// orchestrator/src/services/aidreambees.rs
pub struct AIDreamBeesService {
    orchestrator: Arc<ContainerOrchestrator>,
}

impl AIDreamBeesService {
    pub fn new(orchestrator: Arc<ContainerOrchestrator>) -> Self {
        Self { orchestrator }
    }
    
    pub async fn start_instance(&self) -> Result<ServiceInstance> {
        let config = ServiceConfig {
            environment_vars: vec![
                "DEBUG=False".to_string(),
                format!("SECRET_KEY={}", env::var("SECRET_KEY")?),
                format!("DATABASE_URL={}", env::var("DATABASE_URL")?),
                format!("REDIS_URL={}", env::var("REDIS_URL")?),
                format!("SOLANA_RPC_URL={}", env::var("SOLANA_RPC_URL")?),
                format!("COMFYUI_ENDPOINT={}", self.get_comfyui_endpoint().await?),
            ],
            ports: vec![8000],
            health_check: HealthCheckConfig {
                endpoint: "/api/health/".to_string(),
                interval: Duration::from_secs(30),
                timeout: Duration::from_secs(15),
                retries: 3,
            },
        };
        
        self.orchestrator
            .start_service(ServiceType::AIDreamBees, config)
            .await
    }
    
    async fn get_comfyui_endpoint(&self) -> Result<String> {
        let registry = self.orchestrator.service_registry.read().await;
        let instances = registry.get_by_type(&ServiceType::ComfyUI);
        
        instances
            .iter()
            .find(|i| i.status == ServiceStatus::Running)
            .map(|i| i.endpoint.clone())
            .ok_or_else(|| anyhow!("No ComfyUI instance available"))
    }
}
```

---

## Orchestration Logic

### Auto-Scaling

The orchestrator automatically scales services based on demand:

```rust
// orchestrator/src/scaling.rs
pub struct AutoScaler {
    orchestrator: Arc<ContainerOrchestrator>,
    metrics_collector: Arc<MetricsCollector>,
}

impl AutoScaler {
    pub async fn run(&self) {
        let mut interval = tokio::time::interval(Duration::from_secs(60));
        
        loop {
            interval.tick().await;
            
            // Check ComfyUI scaling
            if let Err(e) = self.scale_comfyui().await {
                eprintln!("ComfyUI scaling error: {}", e);
            }
            
            // Check AIDreamBees scaling
            if let Err(e) = self.scale_aidreambees().await {
                eprintln!("AIDreamBees scaling error: {}", e);
            }
        }
    }
    
    async fn scale_comfyui(&self) -> Result<()> {
        let metrics = self.metrics_collector.get_comfyui_metrics().await?;
        
        let target_replicas = if metrics.queue_length > 10 {
            // Scale up if queue is long
            metrics.current_replicas + 1
        } else if metrics.queue_length == 0 && metrics.current_replicas > 1 {
            // Scale down if no queue and multiple replicas
            metrics.current_replicas - 1
        } else {
            metrics.current_replicas
        };
        
        if target_replicas != metrics.current_replicas {
            self.orchestrator
                .scale_service(ServiceType::ComfyUI, target_replicas)
                .await?;
        }
        
        Ok(())
    }
    
    async fn scale_aidreambees(&self) -> Result<()> {
        let metrics = self.metrics_collector.get_aidreambees_metrics().await?;
        
        let target_replicas = if metrics.request_rate > 100.0 {
            // Scale up if high request rate
            metrics.current_replicas + 1
        } else if metrics.request_rate < 10.0 && metrics.current_replicas > 1 {
            // Scale down if low request rate
            metrics.current_replicas - 1
        } else {
            metrics.current_replicas
        };
        
        if target_replicas != metrics.current_replicas {
            self.orchestrator
                .scale_service(ServiceType::AIDreamBees, target_replicas)
                .await?;
        }
        
        Ok(())
    }
}
```

### Service Discovery

Services are automatically discovered and registered:

```rust
// orchestrator/src/discovery.rs
pub struct ServiceDiscovery {
    orchestrator: Arc<ContainerOrchestrator>,
    solana_client: Arc<SolanaClient>,
}

impl ServiceDiscovery {
    pub async fn discover_services(&self) -> Result<Vec<ServiceInstance>> {
        // Query on-chain service registry
        let on_chain_services = self.solana_client
            .get_service_registry()
            .await?;
        
        // Match with local services
        let registry = self.orchestrator.service_registry.read().await;
        let mut discovered = Vec::new();
        
        for on_chain in on_chain_services {
            if let Some(local) = registry.get(&on_chain.service_id) {
                discovered.push(local.clone());
            }
        }
        
        Ok(discovered)
    }
}
```

---

## Integration with Provider Node

The orchestrator integrates with the provider node to coordinate GPU resources:

```rust
// orchestrator/src/provider_integration.rs
pub struct ProviderIntegration {
    orchestrator: Arc<ContainerOrchestrator>,
    provider_node: Arc<ProviderNode>,
}

impl ProviderIntegration {
    pub async fn handle_inference_job(&self, job: InferenceJob) -> Result<()> {
        // 1. Get or start ComfyUI instance
        let comfyui = self.get_or_start_comfyui().await?;
        
        // 2. Execute workflow
        let result = self.execute_workflow(&comfyui, &job.workflow).await?;
        
        // 3. Update job status
        self.provider_node.complete_job(&job.id, result).await?;
        
        Ok(())
    }
    
    async fn get_or_start_comfyui(&self) -> Result<ServiceInstance> {
        let registry = self.orchestrator.service_registry.read().await;
        let instances = registry.get_by_type(&ServiceType::ComfyUI);
        
        if let Some(instance) = instances.iter().find(|i| i.status == ServiceStatus::Running) {
            return Ok(instance.clone());
        }
        
        // Start new instance
        drop(registry);
        let comfyui_service = ComfyUIService::new(self.orchestrator.clone());
        comfyui_service.start_instance().await
    }
}
```

---

## On-Chain Integration

### Service Registration

Services register themselves on-chain for discovery:

```rust
// orchestrator/src/onchain.rs
impl ContainerOrchestrator {
    async fn register_service_on_chain(
        &self,
        instance: &ServiceInstance,
    ) -> Result<()> {
        let instruction = RegisterServiceInstruction {
            service_type: match instance.service_type {
                ServiceType::ComfyUI => ServiceTypeEnum::ComfyUI,
                ServiceType::AIDreamBees => ServiceTypeEnum::AIDreamBees,
            },
            endpoint: instance.endpoint.clone(),
            capabilities: self.get_capabilities(&instance.service_type),
        };
        
        self.solana_client
            .send_transaction(instruction)
            .await?;
        
        Ok(())
    }
    
    fn get_capabilities(&self, service_type: &ServiceType) -> Vec<String> {
        match service_type {
            ServiceType::ComfyUI => vec![
                "image-generation".to_string(),
                "workflow-execution".to_string(),
                "stable-diffusion".to_string(),
            ],
            ServiceType::AIDreamBees => vec![
                "workflow-management".to_string(),
                "user-interface".to_string(),
                "api-server".to_string(),
            ],
        }
    }
}
```

---

## Scaling & Resource Management

### Resource Limits

```rust
// orchestrator/src/config.rs
pub struct OrchestratorConfig {
    pub max_comfyui_instances: u32,
    pub max_aidreambees_instances: u32,
    pub min_comfyui_instances: u32,
    pub min_aidreambees_instances: u32,
    pub comfyui_resources: ResourceRequirements,
    pub aidreambees_resources: ResourceRequirements,
    pub solana_rpc_url: String,
    pub wallet_path: String,
}

pub struct ResourceRequirements {
    pub memory_gb: u32,
    pub cpu_cores: u32,
    pub gpu_required: bool,
}
```

### Load Balancing

```rust
// orchestrator/src/load_balancer.rs
pub struct LoadBalancer {
    registry: Arc<RwLock<ServiceRegistry>>,
}

impl LoadBalancer {
    pub async fn select_instance(
        &self,
        service_type: &ServiceType,
    ) -> Result<ServiceInstance> {
        let registry = self.registry.read().await;
        let instances = registry.get_by_type(service_type);
        
        // Select instance with least load
        instances
            .iter()
            .filter(|i| i.status == ServiceStatus::Running)
            .min_by_key(|i| self.get_load_score(i))
            .cloned()
            .ok_or_else(|| anyhow!("No available instance"))
    }
    
    fn get_load_score(&self, instance: &ServiceInstance) -> u64 {
        // Calculate load score based on metrics
        // Lower score = less loaded
        0 // Placeholder
    }
}
```

---

## Health Monitoring

### Health Check System

```rust
// orchestrator/src/health.rs
pub struct HealthMonitor {
    registry: Arc<RwLock<ServiceRegistry>>,
}

impl HealthMonitor {
    pub async fn monitor(&self, instance: &ServiceInstance) {
        let instance_id = instance.id.clone();
        let endpoint = instance.endpoint.clone();
        let service_type = instance.service_type.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(30));
            
            loop {
                interval.tick().await;
                
                match self.check_health(&endpoint, &service_type).await {
                    Ok(healthy) => {
                        if !healthy {
                            // Mark as degraded
                            self.update_status(&instance_id, ServiceStatus::Degraded).await;
                        }
                    }
                    Err(_) => {
                        // Mark as failed
                        self.update_status(&instance_id, ServiceStatus::Failed).await;
                    }
                }
            }
        });
    }
    
    async fn check_health(
        &self,
        endpoint: &str,
        service_type: &ServiceType,
    ) -> Result<bool> {
        let health_endpoint = match service_type {
            ServiceType::ComfyUI => format!("{}/system_stats", endpoint),
            ServiceType::AIDreamBees => format!("{}/api/health/", endpoint),
        };
        
        let response = reqwest::get(&health_endpoint)
            .await?;
        
        Ok(response.status().is_success())
    }
}
```

---

## Implementation

### Project Structure

```
orchestrator/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── core.rs              # Orchestrator core
│   ├── registry.rs          # Service registry
│   ├── container.rs         # Container management
│   ├── resources.rs         # Resource allocation
│   ├── scaling.rs           # Auto-scaling
│   ├── health.rs            # Health monitoring
│   ├── discovery.rs         # Service discovery
│   ├── onchain.rs           # On-chain integration
│   ├── load_balancer.rs     # Load balancing
│   ├── config.rs            # Configuration
│   └── services/
│       ├── comfyui.rs       # ComfyUI service
│       └── aidreambees.rs   # AIDreamBees service
├── Dockerfile
└── README.md
```

### Dependencies

```toml
# orchestrator/Cargo.toml
[package]
name = "container-orchestrator"
version = "0.1.0"

[dependencies]
tokio = { version = "1.0", features = ["full"] }
bollard = "0.15"  # Docker client
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
anyhow = "1.0"
reqwest = { version = "0.11", features = ["json"] }
solana-client = "1.18"
anchor-client = "0.28"
```

---

## Deployment

### Docker Compose

```yaml
# orchestrator/docker-compose.yml
version: '3.8'

services:
  orchestrator:
    build:
      context: .
      dockerfile: Dockerfile
    container_name: container-orchestrator
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
      - orchestrator_data:/data
    environment:
      - SOLANA_RPC_URL=${SOLANA_RPC_URL}
      - WALLET_PATH=/app/wallet.json
      - MAX_COMFYUI_INSTANCES=5
      - MAX_AIDREAMBEES_INSTANCES=3
    restart: unless-stopped
    networks:
      - compute_cluster_network

volumes:
  orchestrator_data:

networks:
  compute_cluster_network:
    external: true
```

### Integration with Provider Node

```rust
// provider-node/src/orchestrator_integration.rs
pub struct ProviderNode {
    orchestrator_client: OrchestratorClient,
    // ... other fields
}

impl ProviderNode {
    pub async fn handle_job(&self, job: InferenceJob) -> Result<()> {
        // Delegate to orchestrator
        self.orchestrator_client
            .execute_workflow(job.workflow)
            .await
    }
}
```

---

## Conclusion

The Container Orchestrator provides a comprehensive solution for managing ComfyUI (inference engine) and AIDreamBees (whitelabel server) containers within the decentralized compute cluster platform. It handles:

- **Lifecycle Management**: Starting, stopping, and monitoring containers
- **Resource Allocation**: Efficient GPU and CPU resource management
- **Auto-Scaling**: Dynamic scaling based on demand
- **Health Monitoring**: Continuous health checks and automatic recovery
- **On-Chain Integration**: Service registration and discovery via Solana
- **Load Balancing**: Intelligent request routing

This architecture enables users to deploy private instances of both services while seamlessly integrating with the platform's on-chain orchestration system.

