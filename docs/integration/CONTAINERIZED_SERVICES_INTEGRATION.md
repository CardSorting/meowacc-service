# Containerized Services Integration Guide

## Overview

This document outlines how to incorporate **ComfyUI**, **AIDreamBees**, and **Workflow Editor** (optional) as containerized services that users can deploy privately for their instances within the decentralized compute cluster platform. These services extend the platform's capabilities by providing specialized AI inference workflows and management interfaces.

> **Note**: For detailed information about the container orchestrator that manages these services, see [Container Orchestrator](../architecture/CONTAINER_ORCHESTRATOR.md).

### Service Roles

- **ComfyUI**: The inference engine that executes AI workflows and generates images
- **AIDreamBees**: The whitelabel server that provides user interfaces, workflow management, and API endpoints
- **Workflow Editor** (Optional): Modern React-based frontend for visual workflow building and editing
- **Container Orchestrator**: Manages the lifecycle, scaling, and health of containerized services (see [Container Orchestrator](../architecture/CONTAINER_ORCHESTRATOR.md))

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [ComfyUI Integration](#comfyui-integration)
3. [AIDreamBees Integration](#aidreambees-integration)
4. [Workflow Editor Integration (Optional)](#workflow-editor-integration-optional)
5. [Deployment Strategies](#deployment-strategies)
5. [Service Orchestration](#service-orchestration)
6. [Configuration & Environment](#configuration--environment)
7. [Integration Patterns](#integration-patterns)
8. [Private Instance Deployment](#private-instance-deployment)
9. [Security Considerations](#security-considerations)
10. [Monitoring & Observability](#monitoring--observability)

---

## Architecture Overview

### System Architecture

```
┌─────────────────────────────────────────────────────────────┐
│         Decentralized Compute Cluster Platform               │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────────┐      ┌──────────────────┐            │
│  │  Solana Program  │      │   Coordinator    │            │
│  │  (On-Chain)      │◄────►│   Service       │            │
│  └──────────────────┘      └──────────────────┘            │
│         │                            │                       │
│         │                            │                       │
│         ▼                            ▼                       │
│  ┌──────────────────────────────────────────┐              │
│  │      Provider Node Network                │              │
│  │  ┌──────────────┐  ┌──────────────┐      │              │
│  │  │ Provider 1   │  │ Provider 2   │  ... │              │
│  │  │ (GPU Node)   │  │ (GPU Node)   │      │              │
│  │  └──────────────┘  └──────────────┘      │              │
│  └──────────────────────────────────────────┘              │
│         │                                                    │
│         │ Containerized Services                            │
│         │                                                    │
│  ┌──────┴──────────────────────────────────────┐           │
│  │  Private Instance Services                  │           │
│  │  ┌──────────────┐  ┌──────────────┐         │           │
│  │  │  ComfyUI     │  │ AIDreamBees  │         │           │
│  │  │  Container   │  │  Container   │         │           │
│  │  └──────────────┘  └──────────────┘         │           │
│  └─────────────────────────────────────────────┘           │
│                                                               │
│  ┌──────────────────────────────────────────┐              │
│  │  Frontend Services (Optional)            │              │
│  │  ┌──────────────┐                        │              │
│  │  │  Workflow    │                        │              │
│  │  │  Editor      │                        │              │
│  │  │  (CDN/Static)│                        │              │
│  │  └──────────────┘                        │              │
│  └──────────────────────────────────────────┘              │
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

### Service Architecture

1. **ComfyUI (Inference Engine)**: Specialized visual AI engine for Stable Diffusion workflows
   - Provides advanced node-based workflow execution
   - Handles complex image generation pipelines
   - Exposes REST API for programmatic access
   - **Role**: Primary inference execution engine

2. **AIDreamBees (Whitelabel Server)**: Full-stack Django application for AI content generation
   - Manages user workflows and generation history
   - Provides web UI and REST API
   - Integrates with ComfyUI and external AI services
   - **Role**: User-facing whitelabel server

3. **Workflow Editor (Optional - Whitelabel Frontend)**: Modern React-based node editor
   - Visual workflow builder with drag-and-drop interface
   - Standalone frontend (runs on separate subdomain)
   - Communicates with AIDreamBees backend via REST API
   - Built with React, TypeScript, React Flow, and Tailwind CSS
   - **Role**: Optional visual workflow editor frontend

4. **Container Orchestrator**: Manages container lifecycle and orchestration
   - Handles service deployment, scaling, and health monitoring
   - Integrates with Solana program for on-chain coordination
   - Manages resource allocation and load balancing
   - **Role**: Container lifecycle management (see [Container Orchestrator](../architecture/CONTAINER_ORCHESTRATOR.md))

4. **Decentralized Compute Cluster**: Platform orchestration
   - Manages job matching and execution
   - Handles on-chain payments and state
   - Coordinates model distribution and caching

---

## ComfyUI Integration

### Overview

ComfyUI is a powerful visual AI engine that enables complex Stable Diffusion workflows through a node-based interface. When containerized, it can run in headless mode, exposing only its API endpoints for integration with the decentralized compute cluster.

### Containerization Strategy

#### Dockerfile Structure

```dockerfile
# ComfyUI Headless Container
FROM python:3.11-slim

# Set environment variables
ENV PYTHONUNBUFFERED=1
ENV COMFYUI_HEADLESS=1
ENV COMFYUI_PORT=8188

# Install system dependencies
RUN apt-get update && apt-get install -y \
    git \
    wget \
    curl \
    build-essential \
    libglib2.0-0 \
    libsm6 \
    libxext6 \
    libxrender-dev \
    libgomp1 \
    libgl1-mesa-glx \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /app

# Install Python dependencies
COPY requirements-headless.txt requirements.txt
RUN pip install --no-cache-dir -r requirements.txt

# Copy ComfyUI source
COPY . .

# Create necessary directories
RUN mkdir -p models input output temp

# Expose API port
EXPOSE 8188

# Health check
HEALTHCHECK --interval=30s --timeout=10s --retries=3 \
    CMD curl -f http://localhost:8188/system_stats || exit 1

# Start in headless mode
CMD ["python", "main.py", "--headless", "--listen", "0.0.0.0", "--port", "8188"]
```

### Integration Points

#### 1. API Endpoint Integration

ComfyUI exposes a REST API that can be integrated with the decentralized compute cluster:

```python
# Example: ComfyUI API Client for Provider Node
class ComfyUIProvider:
    def __init__(self, comfyui_endpoint: str):
        self.endpoint = comfyui_endpoint
        self.client = httpx.AsyncClient()
    
    async def execute_workflow(self, workflow_json: dict) -> dict:
        """Execute a ComfyUI workflow via API"""
        # 1. Submit workflow
        response = await self.client.post(
            f"{self.endpoint}/prompt",
            json={"prompt": workflow_json}
        )
        prompt_id = response.json()["prompt_id"]
        
        # 2. Poll for completion
        while True:
            status = await self.client.get(
                f"{self.endpoint}/history/{prompt_id}"
            )
            if status.json()["status"] == "completed":
                break
            await asyncio.sleep(1)
        
        # 3. Retrieve results
        result = await self.client.get(
            f"{self.endpoint}/output/{prompt_id}"
        )
        return result.json()
```

#### 2. Workflow as Inference Function

ComfyUI workflows can be wrapped as Modal-compatible functions:

```python
from solana_inference import InferenceApp, Image

app = InferenceApp("comfyui-service")

# Define ComfyUI container image
comfyui_image = Image.debian_slim().pip_install(
    "torch", "torchvision", "diffusers", "transformers"
)

@app.function(
    image=comfyui_image,
    gpu="A10G",
    model="runwayml/stable-diffusion-v1-5"
)
def generate_with_comfyui(prompt: str, workflow_template: str):
    """Execute ComfyUI workflow for image generation"""
    import requests
    
    # Load ComfyUI workflow template
    workflow = load_workflow_template(workflow_template)
    
    # Inject prompt into workflow
    workflow = inject_prompt(workflow, prompt)
    
    # Execute via ComfyUI API
    comfyui = ComfyUIProvider("http://localhost:8188")
    result = comfyui.execute_workflow(workflow)
    
    return result
```

#### 3. Model Caching Integration

ComfyUI models can leverage the platform's model caching system:

```python
# ComfyUI model paths mapped to platform volumes
MODEL_PATHS = {
    "checkpoints": "/cache/models/checkpoints",  # Platform volume
    "loras": "/cache/models/loras",
    "vae": "/cache/models/vae",
    "controlnet": "/cache/models/controlnet",
}

# Models are automatically cached by the platform
# ComfyUI reads from cached volumes
```

### Deployment Configuration

#### Docker Compose for Private Instance

```yaml
version: '3.8'

services:
  comfyui:
    build:
      context: /path/to/ComfyUI
      dockerfile: Dockerfile.headless
    container_name: comfyui-private
    ports:
      - "8188:8188"
    volumes:
      - comfyui_models:/app/models
      - comfyui_output:/app/output
      - comfyui_input:/app/input
    environment:
      - COMFYUI_PORT=8188
      - HUGGINGFACE_HUB_TOKEN=${HUGGINGFACE_HUB_TOKEN}
      - CIVITAI_API_KEY=${CIVITAI_API_KEY}
    restart: unless-stopped
    networks:
      - compute_cluster_network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8188/system_stats"]
      interval: 30s
      timeout: 10s
      retries: 3

volumes:
  comfyui_models:
  comfyui_output:
  comfyui_input:

networks:
  compute_cluster_network:
    external: true
```

---

## AIDreamBees Integration

### Overview

AIDreamBees is a Django-based full-stack application that provides workflow management, user interfaces, and API endpoints for AI content generation. It can serve as a management layer on top of the decentralized compute cluster.

### Containerization Strategy

#### Dockerfile Structure

```dockerfile
# AIDreamBees Backend Container
FROM python:3.11-slim

# Set metadata
LABEL org.opencontainers.image.title="AIDreamBees Backend API"
LABEL org.opencontainers.image.description="AI content generation management platform"

# Install system dependencies
RUN apt-get update && apt-get install -y \
    build-essential \
    libpq-dev \
    postgresql-client \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Create application user
RUN groupadd -r appuser && useradd --no-log-init -r -g appuser appuser

WORKDIR /app

# Set environment variables
ENV PYTHONUNBUFFERED=1 \
    PYTHONDONTWRITEBYTECODE=1 \
    PYTHONPATH=/app \
    DJANGO_SETTINGS_MODULE=config.settings.production

# Install Python dependencies
COPY backend/requirements/ backend/requirements/
RUN pip install --no-cache-dir -r backend/requirements/production.txt

# Create directories
RUN mkdir -p logs media staticfiles && \
    chown -R appuser:appuser /app

# Copy application
COPY --chown=appuser:appuser backend/ /app/

# Collect static files
RUN python manage.py collectstatic --noinput

# Health check
HEALTHCHECK --interval=30s --timeout=15s --retries=3 \
    CMD curl -f http://localhost:8000/api/health/ || exit 1

USER appuser

EXPOSE 8000
CMD ["/app/deployment/start.sh"]
```

### Integration Points

#### 1. Platform SDK Integration

AIDreamBees can use the decentralized compute cluster SDK:

```python
# backend/apps/comfyui/integrations.py
from solana_inference import InferenceApp

class DecentralizedComputeClient:
    def __init__(self, rpc_url: str, wallet_path: str):
        self.app = InferenceApp("aidreambees-app")
        self.rpc_url = rpc_url
        self.wallet_path = wallet_path
    
    async def submit_generation_job(
        self,
        workflow: dict,
        model: str,
        gpu_type: str = "A10G"
    ) -> str:
        """Submit job to decentralized compute cluster"""
        # Wrap workflow as inference function
        @self.app.function(gpu=gpu_type, model=model)
        def execute_workflow(workflow_data: dict):
            # Execute ComfyUI workflow
            return execute_comfyui_workflow(workflow_data)
        
        # Submit job
        result = await execute_workflow.remote(workflow)
        return result
```

#### 2. Workflow Management

AIDreamBees manages workflows that can be executed on the platform:

```python
# backend/apps/workflows/models.py
from django.db import models

class WorkflowTemplate(models.Model):
    """ComfyUI workflow template"""
    name = models.CharField(max_length=255)
    description = models.TextField()
    workflow_json = models.JSONField()
    model_requirements = models.JSONField(default=list)
    gpu_requirements = models.CharField(max_length=50)
    
    def execute_on_platform(self, user_input: dict) -> dict:
        """Execute workflow on decentralized compute cluster"""
        client = DecentralizedComputeClient(
            rpc_url=settings.SOLANA_RPC_URL,
            wallet_path=settings.WALLET_PATH
        )
        
        # Inject user input into workflow
        workflow = self.inject_input(self.workflow_json, user_input)
        
        # Submit to platform
        return client.submit_generation_job(
            workflow=workflow,
            model=self.model_requirements[0],
            gpu_type=self.gpu_requirements
        )
```

#### 3. User Interface Integration

AIDreamBees provides a web interface that can interact with the platform:

```python
# backend/apps/frontend/views.py
from django.views.decorators.http import require_http_methods
from django.http import JsonResponse

@require_http_methods(["POST"])
def generate_image(request):
    """Generate image using decentralized compute cluster"""
    prompt = request.POST.get("prompt")
    workflow_id = request.POST.get("workflow_id")
    
    # Get workflow template
    workflow = WorkflowTemplate.objects.get(id=workflow_id)
    
    # Execute on platform
    result = workflow.execute_on_platform({
        "prompt": prompt
    })
    
    # Save generation to database
    generation = Generation.objects.create(
        user=request.user,
        workflow=workflow,
        result_url=result["image_url"],
        status="completed"
    )
    
    return JsonResponse({
        "success": True,
        "generation_id": generation.id,
        "image_url": result["image_url"]
    })
```

### Deployment Configuration

#### Docker Compose for Private Instance

```yaml
version: '3.8'

services:
  aidreambees:
    build:
      context: /path/to/AIDreamBees
      dockerfile: backend/deployment/Dockerfile.fly
    container_name: aidreambees-private
    ports:
      - "8000:8000"
    volumes:
      - aidreambees_media:/app/media
      - aidreambees_static:/app/staticfiles
    environment:
      - DEBUG=False
      - SECRET_KEY=${SECRET_KEY}
      - DATABASE_URL=${DATABASE_URL}
      - REDIS_URL=${REDIS_URL}
      - SOLANA_RPC_URL=${SOLANA_RPC_URL}
      - WALLET_PATH=${WALLET_PATH}
    depends_on:
      - redis
      - postgres
    restart: unless-stopped
    networks:
      - compute_cluster_network
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8000/api/health/"]
      interval: 30s
      timeout: 15s
      retries: 3

  redis:
    image: redis:7-alpine
    container_name: aidreambees-redis
    volumes:
      - redis_data:/data
    networks:
      - compute_cluster_network

  postgres:
    image: postgres:15-alpine
    container_name: aidreambees-postgres
    environment:
      - POSTGRES_DB=${POSTGRES_DB}
      - POSTGRES_USER=${POSTGRES_USER}
      - POSTGRES_PASSWORD=${POSTGRES_PASSWORD}
    volumes:
      - postgres_data:/var/lib/postgresql/data
    networks:
      - compute_cluster_network

volumes:
  aidreambees_media:
  aidreambees_static:
  redis_data:
  postgres_data:

networks:
  compute_cluster_network:
    external: true
```

---

## Workflow Editor Integration (Optional)

### Overview

The Workflow Editor is an **optional** modern React-based frontend application that provides a visual node-based interface for building and editing ComfyUI workflows. It runs as a standalone frontend service, typically deployed to **Google Cloud Run** for serverless hosting, and communicates with the AIDreamBees backend via REST API.

**Key Features:**
- 🎨 Modern UI built with React 18, TypeScript, and Tailwind CSS
- 🔄 React Flow-based node editor with smooth interactions
- 🎯 Full ComfyUI workflow format compatibility
- ☁️ **Cloud Run deployment** - Serverless hosting with automatic scaling
- ⚡ Real-time workflow execution
- 💾 Export/import workflows as JSON

> **Quick Start**: For step-by-step Cloud Run deployment, see [Integrate Workflow Editor](../tasks/04-integrate/INTEGRATE_WORKFLOW_EDITOR.md)

### Architecture

```
┌─────────────────────────────────────────┐
│  Workflow Editor (Frontend)             │
│  - React + TypeScript                   │
│  - React Flow (Node Editor)             │
│  - Tailwind CSS                         │
│  - Deployed on Cloud Run (Serverless)   │
└──────────────┬──────────────────────────┘
               │ REST API
               │ (CORS-enabled)
               ▼
┌─────────────────────────────────────────┐
│  AIDreamBees Backend                    │
│  - Django REST API                     │
│  - Workflow Management                 │
│  - Authentication (JWT)                │
└──────────────┬──────────────────────────┘
               │
               ▼
┌─────────────────────────────────────────┐
│  ComfyUI (Inference Engine)            │
│  - Workflow Execution                  │
│  - Image Generation                     │
└─────────────────────────────────────────┘
```

### Containerization Strategy

The Workflow Editor is a static frontend application. **Google Cloud Run is the recommended deployment method** for production use, providing serverless hosting with automatic scaling.

#### Option 1: Google Cloud Run (Recommended for Production)

Deploy to Cloud Run for serverless hosting with automatic scaling:

```dockerfile
# Multi-stage build for Cloud Run
FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package.json package-lock.json ./

# Install dependencies
RUN npm ci

# Copy source files
COPY . .

# Build argument for API URL
ARG VITE_API_BASE_URL
ENV VITE_API_BASE_URL=${VITE_API_BASE_URL}

# Build the application
RUN npm run build

# Stage 2: Production with Nginx
FROM nginx:alpine

# Copy built assets from builder
COPY --from=builder /app/dist /usr/share/nginx/html

# Create nginx config for Cloud Run (uses PORT env var)
RUN echo 'server { \
    listen ${PORT}; \
    server_name _; \
    root /usr/share/nginx/html; \
    index index.html; \
    location / { \
        try_files $uri $uri/ /index.html; \
    } \
    location ~* \.(js|css|png|jpg|jpeg|gif|ico|svg|woff|woff2)$ { \
        expires 1y; \
        add_header Cache-Control "public, immutable"; \
    } \
    location /health { \
        access_log off; \
        return 200 "healthy\n"; \
        add_header Content-Type text/plain; \
    } \
}' > /etc/nginx/conf.d/default.conf

# Cloud Run uses PORT environment variable
ENV PORT=8080
EXPOSE 8080

# Start nginx with PORT from environment
CMD sh -c "sed -i 's/listen \${PORT}/listen '"'"'$PORT'"'"'/g' /etc/nginx/conf.d/default.conf && nginx -g 'daemon off;'"
```

**Deploy to Cloud Run:**

```bash
# Build and push image
docker build \
  --build-arg VITE_API_BASE_URL=https://aidreambees-XXXXX.run.app \
  -t gcr.io/YOUR_PROJECT_ID/workflow-editor:latest \
  .

docker push gcr.io/YOUR_PROJECT_ID/workflow-editor:latest

# Deploy to Cloud Run
gcloud run deploy workflow-editor \
  --image gcr.io/YOUR_PROJECT_ID/workflow-editor:latest \
  --platform managed \
  --region us-central1 \
  --allow-unauthenticated \
  --memory 512Mi \
  --cpu 1 \
  --max-instances 10 \
  --min-instances 0
```

**Benefits:**
- ✅ Automatic scaling (scale to zero when idle)
- ✅ Pay only for traffic
- ✅ Built-in SSL and CDN
- ✅ Easy integration with other Cloud Run services
- ✅ High availability

#### Option 2: Docker Compose (Self-Hosted)

For self-hosted deployments:

```yaml
version: '3.8'

services:
  workflow-editor:
    build:
      context: /path/to/workflow-editor
      dockerfile: Dockerfile
      args:
        VITE_API_BASE_URL: ${API_BASE_URL}
    ports:
      - "3000:80"
    environment:
      - NODE_ENV=production
    restart: unless-stopped
    networks:
      - compute_cluster_network
    depends_on:
      - aidreambees

networks:
  compute_cluster_network:
    external: true
```

#### Option 3: CDN/Static Hosting (Alternative)

For alternative hosting options:
- **Vercel** (instant deployment, automatic CDN)
- **Netlify** (instant deployment, automatic CDN)
- **CloudFront** (AWS)
- **Cloudflare Pages** (free tier available)

### Integration with AIDreamBees

#### Backend API Endpoints

The Workflow Editor communicates with AIDreamBees via these endpoints:

```python
# backend/apps/workflows/urls.py
urlpatterns = [
    path('api/workflows/node-types/', views.get_node_types, name='node-types'),
    path('api/workflows/validate/', views.validate_workflow, name='validate'),
    path('api/workflows/execute-visual/', views.execute_visual_workflow, name='execute-visual'),
    path('api/workflows/convert/visual-to-comfy/', views.convert_visual_to_comfy, name='convert'),
    path('api/workflows/task-status/<task_id>/', views.get_task_status, name='task-status'),
]
```

#### CORS Configuration

For on-demand Cloud Run deployments, use **dynamic CORS handling** instead of static URLs:

```python
# backend/config/settings/production.py
# Pattern-based CORS for dynamic Cloud Run URLs
CORS_ALLOWED_ORIGIN_REGEXES = [
    r"^https://.*\.run\.app$",  # All Cloud Run services
    r"^https://.*\.yourdomain\.com$",  # Custom domains
]

CORS_ALLOW_CREDENTIALS = True

CSRF_TRUSTED_ORIGINS = [
    r"^https://.*\.run\.app$",
    r"^https://.*\.yourdomain\.com$",
]
```

> **Important**: For production deployments with security requirements, see **[Dynamic CORS Handling](./DYNAMIC_CORS_HANDLING.md)** for:
> - Pattern-based CORS (fast, simple)
> - Service registry integration (most secure)
> - Dynamic CORS middleware
> - Security best practices

### Environment Configuration

#### Development

```env
VITE_API_BASE_URL=http://localhost:8000
```

#### Production

```env
VITE_API_BASE_URL=https://yourdomain.com
```

### Deployment Checklist

- [ ] Build static assets with correct `VITE_API_BASE_URL`
- [ ] Create Cloud Run Dockerfile
- [ ] Build and push Docker image to GCR
- [ ] Deploy to Cloud Run
- [ ] Get Cloud Run service URL
- [ ] Configure CORS in Django backend with Cloud Run URL
- [ ] Test health endpoint
- [ ] Test API connectivity
- [ ] Verify authentication flow
- [ ] Test workflow execution
- [ ] Configure custom domain (optional)
- [ ] Set up Cloud Build for automated deployments (optional)

### Service Registration (Optional)

If using the container orchestrator, register the frontend service:

```python
from inference_api.services import register_frontend_service

register_frontend_service(
    name="workflow-editor",
    endpoint="https://editor.yourdomain.com",
    type="frontend",
    backend_service="aidreambees",
    capabilities=["workflow_editing", "visual_builder", "workflow_execution"]
)
```

### Benefits of Optional Deployment

1. **Flexibility**: Deploy only if you need visual workflow editing
2. **Separation of Concerns**: Frontend separate from backend
3. **Scalability**: Static frontend can be served via CDN globally
4. **Cost Efficiency**: Can use free-tier CDN hosting (Vercel/Netlify)
5. **Easy Updates**: Frontend updates don't require backend redeployment

### When to Deploy

**Deploy Workflow Editor if:**
- ✅ You want a visual workflow builder interface
- ✅ Users need to create/edit workflows visually
- ✅ You want to provide a modern, user-friendly UI
- ✅ You have a subdomain available for frontend

**Skip Workflow Editor if:**
- ❌ You only need programmatic API access
- ❌ Users will use ComfyUI directly
- ❌ You prefer minimal deployment footprint
- ❌ You're using AIDreamBees built-in UI only

---

## Deployment Strategies

### Strategy 1: Provider-Side Deployment

Deploy services directly on provider nodes alongside GPU inference:

```
Provider Node
├── GPU Inference Engine
├── ComfyUI Container (Port 8188)
├── AIDreamBees Container (Port 8000)
└── Model Cache Volumes
```

**Advantages:**
- Low latency (services co-located with GPU)
- Efficient resource utilization
- Direct access to cached models

**Use Cases:**
- High-throughput generation workflows
- Real-time interactive applications
- Private provider instances

### Strategy 2: Separate Service Layer

Deploy services in a dedicated service layer, separate from provider nodes:

```
Service Layer
├── ComfyUI Service (Load Balanced)
├── AIDreamBees Service (Load Balanced)
└── API Gateway

Provider Network
└── GPU Inference Nodes
```

**Advantages:**
- Independent scaling
- Better isolation
- Centralized management

**Use Cases:**
- Multi-tenant deployments
- Enterprise deployments
- High availability requirements

### Strategy 3: Hybrid Deployment

Combine both strategies for optimal performance:

```
┌─────────────────────────────────────┐
│  Service Layer (Public APIs)       │
│  - AIDreamBees (Management)        │
│  - API Gateway                      │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│  Provider Network                   │
│  - ComfyUI (Per Provider)           │
│  - GPU Inference                    │
└─────────────────────────────────────┘
```

---

## Service Orchestration

### Integration with Solana Program

Services can register themselves on-chain and be discovered by the platform:

```rust
// Solana Program: Service Registry
#[account]
pub struct ServiceRegistry {
    pub service_id: String,
    pub service_type: ServiceType,
    pub endpoint: String,
    pub capabilities: Vec<String>,
    pub provider_pubkey: Pubkey,
    pub registered_at: i64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub enum ServiceType {
    ComfyUI,
    AIDreamBees,
    Custom(String),
}

// Register service
pub fn register_service(
    ctx: Context<RegisterService>,
    service_type: ServiceType,
    endpoint: String,
    capabilities: Vec<String>,
) -> Result<()> {
    let service = &mut ctx.accounts.service_registry;
    service.service_type = service_type;
    service.endpoint = endpoint;
    service.capabilities = capabilities;
    service.provider_pubkey = ctx.accounts.provider.key();
    service.registered_at = Clock::get()?.unix_timestamp;
    Ok(())
}
```

### Service Discovery

Clients can discover available services:

```python
# Client SDK: Service Discovery
class ServiceDiscovery:
    def __init__(self, program: Program):
        self.program = program
    
    async def find_comfyui_services(self) -> List[ServiceInfo]:
        """Find available ComfyUI services"""
        services = await self.program.account["ServiceRegistry"].all()
        return [
            s for s in services
            if s.service_type == ServiceType.ComfyUI
        ]
    
    async def find_aidreambees_services(self) -> List[ServiceInfo]:
        """Find available AIDreamBees services"""
        services = await self.program.account["ServiceRegistry"].all()
        return [
            s for s in services
            if s.service_type == ServiceType.AIDreamBees
        ]
```

---

## Configuration & Environment

### Environment Variables

#### ComfyUI Container

```bash
# ComfyUI Configuration
COMFYUI_PORT=8188
COMFYUI_HEADLESS=1
HUGGINGFACE_HUB_TOKEN=your_token_here
CIVITAI_API_KEY=your_key_here

# Model Paths (mapped to platform volumes)
MODELS_CHECKPOINTS_PATH=/cache/models/checkpoints
MODELS_LORAS_PATH=/cache/models/loras
MODELS_VAE_PATH=/cache/models/vae

# Platform Integration
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
PROVIDER_WALLET_PATH=/app/wallet.json
```

#### AIDreamBees Container

```bash
# Django Configuration
DEBUG=False
SECRET_KEY=your_secret_key
ALLOWED_HOSTS=localhost,aidreambees.example.com

# Database
DATABASE_URL=postgresql://user:pass@postgres:5432/aidreambees

# Redis
REDIS_URL=redis://redis:6379/0

# Platform Integration
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
WALLET_PATH=/app/wallet.json
PLATFORM_PROGRAM_ID=your_program_id

# External Services
COMFYUI_ENDPOINT=http://comfyui:8188
RUNPOD_API_KEY=your_key_here
```

### Volume Mounts

Services can share volumes with the platform for model caching:

```yaml
volumes:
  # Platform-managed model cache
  platform_model_cache:
    driver: local
    driver_opts:
      type: nfs
      o: addr=platform-storage,nolock,soft
      device: ":/models"

  # Service-specific storage
  comfyui_output:
    driver: local
  aidreambees_media:
    driver: local
```

---

## Integration Patterns

### Pattern 1: Direct API Integration

ComfyUI and AIDreamBees communicate directly via REST APIs:

```python
# AIDreamBees calls ComfyUI directly
class ComfyUIIntegration:
    def __init__(self, endpoint: str):
        self.endpoint = endpoint
    
    async def generate_image(self, workflow: dict) -> dict:
        async with httpx.AsyncClient() as client:
            response = await client.post(
                f"{self.endpoint}/prompt",
                json={"prompt": workflow}
            )
            return response.json()
```

### Pattern 2: Platform-Mediated Integration

Services communicate through the decentralized compute cluster:

```python
# AIDreamBees submits job to platform
# Platform routes to ComfyUI provider
class PlatformMediatedIntegration:
    def __init__(self, platform_client: InferenceApp):
        self.platform = platform_client
    
    async def generate_image(self, workflow: dict) -> dict:
        # Submit to platform
        result = await self.platform.submit_job(
            workflow=workflow,
            service_type="comfyui"
        )
        return result
```

### Pattern 3: Event-Driven Integration

Services communicate via events on the blockchain:

```rust
// Solana Program: Event Emission
pub fn submit_workflow_job(
    ctx: Context<SubmitWorkflow>,
    workflow: WorkflowData,
) -> Result<()> {
    // Emit event for service to pick up
    emit!(WorkflowJobSubmitted {
        job_id: ctx.accounts.job.key(),
        workflow: workflow,
        service_type: ServiceType::ComfyUI,
    });
    Ok(())
}
```

---

## Private Instance Deployment

### User Deployment Flow

1. **Service Registration**
   ```bash
   # User registers their private instance
   solana-inference register-service \
     --type comfyui \
     --endpoint https://user-instance.com/comfyui \
     --capabilities "image-generation,workflow-execution"
   ```

2. **Container Deployment**
   ```bash
   # User deploys containers
   docker-compose up -d
   ```

3. **Platform Integration**
   ```python
   # User configures integration
   from solana_inference import InferenceApp
   
   app = InferenceApp("user-private-instance")
   
   # Services are automatically discovered
   comfyui_service = app.discover_service("comfyui")
   ```

### Private Instance Architecture

```
User's Private Infrastructure
├── ComfyUI Container
│   ├── Exposed on user's domain
│   ├── Authenticated access
│   └── Integrated with platform
│
├── AIDreamBees Container
│   ├── User management
│   ├── Workflow templates
│   └── Generation history
│
└── Platform Integration
    ├── Service registry (on-chain)
    ├── Job submission (on-chain)
    └── Payment processing (on-chain)
```

### Access Control

Private instances can implement access control:

```python
# AIDreamBees: API Authentication
from rest_framework.permissions import IsAuthenticated

class GenerationViewSet(viewsets.ModelViewSet):
    permission_classes = [IsAuthenticated]
    
    def create(self, request):
        # User must be authenticated
        # Job submitted to platform with user's wallet
        pass
```

---

## Security Considerations

### 1. Container Security

- **Non-root users**: Both services run as non-root users
- **Minimal base images**: Use slim Python images
- **Secret management**: Use environment variables or secrets management
- **Network isolation**: Use Docker networks for service isolation

### 2. API Security

- **Authentication**: Implement API key or OAuth authentication
- **Rate limiting**: Prevent abuse
- **Input validation**: Validate all user inputs
- **HTTPS**: Use TLS for all communications

### 3. Platform Integration Security

- **Wallet security**: Secure private keys
- **Transaction signing**: Use hardware wallets when possible
- **Access control**: Implement proper authorization

### 4. Data Privacy

- **User data**: Encrypt sensitive user data
- **Model data**: Secure model storage
- **Logging**: Avoid logging sensitive information

---

## Monitoring & Observability

### Health Checks

Both services implement health check endpoints:

```python
# ComfyUI Health Check
@app.get("/health")
async def health_check():
    return {
        "status": "healthy",
        "version": COMFYUI_VERSION,
        "models_loaded": get_loaded_models_count()
    }

# AIDreamBees Health Check
@api_view(['GET'])
def health_check(request):
    return JsonResponse({
        "status": "healthy",
        "database": check_database(),
        "redis": check_redis(),
        "platform": check_platform_connection()
    })
```

### Metrics Collection

Services can expose metrics for monitoring:

```python
# Prometheus metrics
from prometheus_client import Counter, Histogram

generation_requests = Counter(
    'comfyui_generation_requests_total',
    'Total generation requests'
)

generation_duration = Histogram(
    'comfyui_generation_duration_seconds',
    'Generation duration'
)
```

### Logging

Structured logging for observability:

```python
import structlog

logger = structlog.get_logger()

logger.info(
    "workflow_executed",
    workflow_id=workflow_id,
    duration=duration,
    model=model_name,
    gpu_type=gpu_type
)
```

---

## Example Deployment

### Complete Docker Compose Setup

```yaml
version: '3.8'

services:
  # ComfyUI Service
  comfyui:
    build:
      context: /path/to/ComfyUI
      dockerfile: Dockerfile.headless
    container_name: comfyui-private
    ports:
      - "8188:8188"
    volumes:
      - platform_models:/cache/models
      - comfyui_output:/app/output
    environment:
      - COMFYUI_PORT=8188
      - HUGGINGFACE_HUB_TOKEN=${HUGGINGFACE_HUB_TOKEN}
    networks:
      - compute_cluster
    restart: unless-stopped

  # AIDreamBees Service
  aidreambees:
    build:
      context: /path/to/AIDreamBees
      dockerfile: backend/deployment/Dockerfile.fly
    container_name: aidreambees-private
    ports:
      - "8000:8000"
    volumes:
      - aidreambees_media:/app/media
    environment:
      - DATABASE_URL=${DATABASE_URL}
      - REDIS_URL=${REDIS_URL}
      - SOLANA_RPC_URL=${SOLANA_RPC_URL}
      - COMFYUI_ENDPOINT=http://comfyui:8188
    depends_on:
      - comfyui
      - postgres
      - redis
    networks:
      - compute_cluster
    restart: unless-stopped

  # Supporting Services
  postgres:
    image: postgres:15-alpine
    volumes:
      - postgres_data:/var/lib/postgresql/data
    environment:
      - POSTGRES_DB=${POSTGRES_DB}
      - POSTGRES_USER=${POSTGRES_USER}
      - POSTGRES_PASSWORD=${POSTGRES_PASSWORD}
    networks:
      - compute_cluster

  redis:
    image: redis:7-alpine
    volumes:
      - redis_data:/data
    networks:
      - compute_cluster

volumes:
  platform_models:
    external: true  # Managed by platform
  comfyui_output:
  aidreambees_media:
  postgres_data:
  redis_data:

networks:
  compute_cluster:
    external: true  # Platform network
```

### Deployment Script

```bash
#!/bin/bash
# deploy-private-instance.sh

set -e

echo "🚀 Deploying private instance services..."

# 1. Build containers
docker-compose build

# 2. Start services
docker-compose up -d

# 3. Wait for health checks
echo "⏳ Waiting for services to be healthy..."
sleep 30

# 4. Register services on-chain
echo "📝 Registering services on-chain..."
solana-inference register-service \
  --type comfyui \
  --endpoint http://localhost:8188 \
  --capabilities "image-generation"

solana-inference register-service \
  --type aidreambees \
  --endpoint http://localhost:8000 \
  --capabilities "workflow-management,user-interface"

echo "✅ Private instance deployed successfully!"
echo "   ComfyUI: http://localhost:8188"
echo "   AIDreamBees: http://localhost:8000"
```

---

## Conclusion

This guide provides a comprehensive approach to integrating ComfyUI and AIDreamBees as containerized services within the decentralized compute cluster platform. By following these patterns, users can:

1. **Deploy private instances** of specialized AI services
2. **Integrate seamlessly** with the platform's orchestration
3. **Leverage platform features** like model caching and payment processing
4. **Maintain security and isolation** while benefiting from decentralization

The architecture supports multiple deployment strategies, from provider-side co-location to separate service layers, allowing users to choose the approach that best fits their needs.

---

## Additional Resources

- **[Container Orchestrator](../architecture/CONTAINER_ORCHESTRATOR.md)** - Detailed orchestrator architecture and implementation
- [ComfyUI Documentation](https://github.com/comfyanonymous/ComfyUI)
- [AIDreamBees Backend README](../../AIDreamBees/backend/README.md)
- [Platform Architecture](../architecture/MODAL_MIRROR_ARCHITECTURE.md)
- [Platform Features](../architecture/FEATURES.md)

