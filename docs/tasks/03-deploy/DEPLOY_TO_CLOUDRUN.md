# Deploy to Google Cloud Run

**Goal**: Deploy ComfyUI, AIDreamBees, and optionally Workflow Editor to Google Cloud Run for serverless container hosting.

**Time**: 60-90 minutes  
**Prerequisites**: GCP account, gcloud CLI installed, Docker configured

---

## Overview

Google Cloud Run provides serverless container hosting with automatic scaling, pay-per-use pricing, and seamless integration with the Solana-based decentralized compute cluster.

**Benefits:**
- ✅ Automatic scaling (scale to zero when idle)
- ✅ Pay only for execution time
- ✅ High availability and reliability
- ✅ Built-in load balancing
- ✅ Easy integration with GCP services

---

## Prerequisites

### Step 1: Install GCP CLI

```bash
# Install gcloud CLI (if not installed)
# macOS
brew install google-cloud-sdk

# Linux
curl https://sdk.cloud.google.com | bash

# Verify installation
gcloud --version
```

**Status**: [ ] gcloud CLI installed

---

### Step 2: Authenticate and Configure

```bash
# Login to GCP
gcloud auth login

# Set your project
gcloud config set project YOUR_PROJECT_ID

# Enable required APIs
gcloud services enable \
  run.googleapis.com \
  cloudbuild.googleapis.com \
  containerregistry.googleapis.com \
  pubsub.googleapis.com

# Set default region
gcloud config set run/region us-central1
```

**Status**: [ ] GCP configured

---

### Step 3: Configure Docker for GCP

```bash
# Configure Docker to use gcloud as credential helper
gcloud auth configure-docker

# Verify Docker can push to GCR
docker pull hello-world
docker tag hello-world gcr.io/YOUR_PROJECT_ID/hello-world
docker push gcr.io/YOUR_PROJECT_ID/hello-world
```

**Status**: [ ] Docker configured for GCP

---

## Deploy ComfyUI to Cloud Run

### Step 1: Prepare ComfyUI Dockerfile

Create `Dockerfile.comfyui.cloudrun`:

```dockerfile
FROM python:3.11-slim

# Install system dependencies
RUN apt-get update && apt-get install -y \
    git \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /app

# Install ComfyUI
RUN git clone https://github.com/comfyanonymous/ComfyUI.git .

# Install Python dependencies
RUN pip install --no-cache-dir -r requirements.txt

# Expose port (Cloud Run uses PORT env var)
ENV PORT=8080
EXPOSE 8080

# Health check
HEALTHCHECK --interval=30s --timeout=10s --retries=3 \
    CMD curl -f http://localhost:${PORT}/system_stats || exit 1

# Start ComfyUI (Cloud Run requires listening on PORT env var)
CMD python main.py --listen 0.0.0.0 --port ${PORT}
```

**Status**: [ ] Dockerfile created

---

### Step 2: Build and Push Image

```bash
# Build Docker image
docker build \
  -f Dockerfile.comfyui.cloudrun \
  -t gcr.io/YOUR_PROJECT_ID/comfyui:latest \
  /path/to/ComfyUI

# Push to Google Container Registry
docker push gcr.io/YOUR_PROJECT_ID/comfyui:latest
```

**Status**: [ ] Image built and pushed

---

### Step 3: Deploy to Cloud Run

```bash
gcloud run deploy comfyui \
  --image gcr.io/YOUR_PROJECT_ID/comfyui:latest \
  --platform managed \
  --region us-central1 \
  --allow-unauthenticated \
  --memory 8Gi \
  --cpu 4 \
  --timeout 3600 \
  --max-instances 10 \
  --min-instances 0 \
  --set-env-vars COMFYUI_PORT=8080 \
  --port 8080
```

**Status**: [ ] ComfyUI deployed to Cloud Run

---

### Step 4: Get Service URL

```bash
# Get service URL
gcloud run services describe comfyui \
  --region us-central1 \
  --format 'value(status.url)'

# Test service
curl https://comfyui-XXXXX.run.app/system_stats
```

**Status**: [ ] Service URL obtained and tested

---

## Deploy AIDreamBees to Cloud Run

### Step 1: Prepare AIDreamBees Dockerfile

Create `Dockerfile.aidreambees.cloudrun`:

```dockerfile
FROM python:3.11-slim

# Install system dependencies
RUN apt-get update && apt-get install -y \
    build-essential \
    libpq-dev \
    postgresql-client \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy requirements
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

# Copy application
COPY . .

# Collect static files
RUN python manage.py collectstatic --noinput

# Expose port
ENV PORT=8080
EXPOSE 8080

# Health check
HEALTHCHECK --interval=30s --timeout=10s --retries=3 \
    CMD curl -f http://localhost:${PORT}/api/health/ || exit 1

# Start Django (Cloud Run uses PORT env var)
CMD exec gunicorn \
    --bind 0.0.0.0:${PORT} \
    --workers 2 \
    --threads 4 \
    --timeout 300 \
    config.wsgi:application
```

**Status**: [ ] Dockerfile created

---

### Step 2: Build and Push Image

```bash
# Build Docker image
docker build \
  -f Dockerfile.aidreambees.cloudrun \
  -t gcr.io/YOUR_PROJECT_ID/aidreambees:latest \
  /path/to/AIDreamBees

# Push to Google Container Registry
docker push gcr.io/YOUR_PROJECT_ID/aidreambees:latest
```

**Status**: [ ] Image built and pushed

---

### Step 3: Deploy to Cloud Run

```bash
gcloud run deploy aidreambees \
  --image gcr.io/YOUR_PROJECT_ID/aidreambees:latest \
  --platform managed \
  --region us-central1 \
  --allow-unauthenticated \
  --memory 2Gi \
  --cpu 2 \
  --timeout 300 \
  --max-instances 20 \
  --min-instances 1 \
  --set-env-vars \
    DATABASE_URL=${DATABASE_URL},\
    REDIS_URL=${REDIS_URL},\
    SECRET_KEY=${SECRET_KEY},\
    SOLANA_RPC_URL=${SOLANA_RPC_URL} \
  --set-secrets WALLET_KEY=wallet-key:latest \
  --port 8080
```

**Status**: [ ] AIDreamBees deployed to Cloud Run

---

## Deploy Workflow Editor to Cloud Run (Optional)

### Step 1: Build Static Assets

```bash
cd /path/to/workflow-editor

# Set environment variable
export VITE_API_BASE_URL=https://your-aidreambees-url.run.app

# Build
npm run build
```

**Status**: [ ] Static assets built

---

### Step 2: Create Nginx Dockerfile

Create `Dockerfile.workflow-editor.cloudrun`:

```dockerfile
FROM nginx:alpine

# Copy built assets
COPY dist /usr/share/nginx/html

# Copy nginx config
COPY nginx.conf /etc/nginx/conf.d/default.conf

# Cloud Run uses PORT env var
ENV PORT=8080
EXPOSE 8080

# Modify nginx to use PORT env var
RUN echo 'server { \
    listen ${PORT}; \
    server_name _; \
    root /usr/share/nginx/html; \
    index index.html; \
    location / { \
        try_files $uri $uri/ /index.html; \
    } \
}' > /etc/nginx/conf.d/default.conf

CMD ["sh", "-c", "sed -i 's/listen 80/listen ${PORT}/g' /etc/nginx/conf.d/default.conf && nginx -g 'daemon off;'"]
```

**Status**: [ ] Dockerfile created

---

### Step 3: Build and Deploy

```bash
# Build image
docker build \
  -f Dockerfile.workflow-editor.cloudrun \
  -t gcr.io/YOUR_PROJECT_ID/workflow-editor:latest \
  /path/to/workflow-editor

# Push
docker push gcr.io/YOUR_PROJECT_ID/workflow-editor:latest

# Deploy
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

**Status**: [ ] Workflow Editor deployed to Cloud Run

---

## Using Cloud Build (Automated)

### Create cloudbuild.yaml

Create `cloudbuild.yaml` for automated builds:

```yaml
steps:
  # Build ComfyUI
  - name: 'gcr.io/cloud-builders/docker'
    args: ['build', '-t', 'gcr.io/$PROJECT_ID/comfyui:$SHORT_SHA', '-f', 'Dockerfile.comfyui.cloudrun', '.']
  
  # Push ComfyUI
  - name: 'gcr.io/cloud-builders/docker'
    args: ['push', 'gcr.io/$PROJECT_ID/comfyui:$SHORT_SHA']
  
  # Deploy ComfyUI
  - name: 'gcr.io/google.com/cloudsdktool/cloud-sdk'
    entrypoint: gcloud
    args:
      - 'run'
      - 'deploy'
      - 'comfyui'
      - '--image=gcr.io/$PROJECT_ID/comfyui:$SHORT_SHA'
      - '--region=us-central1'
      - '--platform=managed'
      - '--allow-unauthenticated'
      - '--memory=8Gi'
      - '--cpu=4'
      - '--timeout=3600'

images:
  - 'gcr.io/$PROJECT_ID/comfyui:$SHORT_SHA'
```

**Status**: [ ] Cloud Build configuration created

---

### Trigger Cloud Build

```bash
# Submit build
gcloud builds submit --config cloudbuild.yaml

# Or set up automatic builds on Git push
gcloud builds triggers create github \
  --repo-name=YOUR_REPO \
  --branch-pattern="^main$" \
  --build-config=cloudbuild.yaml
```

**Status**: [ ] Cloud Build configured

---

## Configure Service Integration

### Step 1: Register Services with Solana

```python
from inference_api.integration import CloudRunServiceRegistry

registry = CloudRunServiceRegistry()

# Register ComfyUI
await registry.register_service(
    service_type="comfyui",
    cloud_run_url="https://comfyui-XXXXX.run.app",
    region="us-central1",
    capabilities=["image-generation", "workflow-execution"]
)

# Register AIDreamBees
await registry.register_service(
    service_type="aidreambees",
    cloud_run_url="https://aidreambees-XXXXX.run.app",
    region="us-central1",
    capabilities=["workflow-management", "api-server"]
)
```

**Status**: [ ] Services registered with Solana

---

### Step 2: Configure CORS

For on-demand Cloud Run deployments, use **dynamic CORS handling**:

**Quick Setup**:

```python
# backend/config/settings/production.py
# Allow all Cloud Run URLs matching pattern
CORS_ALLOWED_ORIGIN_REGEXES = [
    r"^https://.*\.run\.app$",  # All Cloud Run services
    r"^https://.*\.yourdomain\.com$",  # Custom domains
]
```

**For detailed CORS configuration**, see **[Dynamic CORS Handling](../../integration/DYNAMIC_CORS_HANDLING.md)**.

**Status**: [ ] CORS configured

---

## Monitoring and Logging

### View Logs

```bash
# View ComfyUI logs
gcloud run services logs read comfyui --region us-central1

# View AIDreamBees logs
gcloud run services logs read aidreambees --region us-central1

# Follow logs in real-time
gcloud run services logs tail comfyui --region us-central1
```

**Status**: [ ] Logs accessible

---

### View Metrics

```bash
# View service metrics in Cloud Console
# https://console.cloud.google.com/run

# Or use gcloud
gcloud run services describe comfyui \
  --region us-central1 \
  --format yaml
```

**Status**: [ ] Metrics accessible

---

## Cost Optimization

### Configure Auto-Scaling

```bash
# Scale to zero when idle (saves costs)
gcloud run services update comfyui \
  --region us-central1 \
  --min-instances 0 \
  --max-instances 10

# Keep minimum instances for faster response
gcloud run services update aidreambees \
  --region us-central1 \
  --min-instances 1 \
  --max-instances 20
```

**Status**: [ ] Auto-scaling configured

---

### Set Resource Limits

```bash
# Adjust memory and CPU based on usage
gcloud run services update comfyui \
  --region us-central1 \
  --memory 4Gi \
  --cpu 2
```

**Status**: [ ] Resource limits optimized

---

## Deployment Checklist

- [ ] gcloud CLI installed and configured
- [ ] GCP project set up
- [ ] Required APIs enabled
- [ ] Docker configured for GCP
- [ ] ComfyUI Dockerfile created
- [ ] ComfyUI deployed to Cloud Run
- [ ] AIDreamBees Dockerfile created
- [ ] AIDreamBees deployed to Cloud Run
- [ ] Workflow Editor deployed (optional)
- [ ] Services registered with Solana
- [ ] CORS configured
- [ ] Logs and metrics accessible
- [ ] Auto-scaling configured
- [ ] Cost optimization applied

---

## Troubleshooting

### Build Failures
**Problem**: Docker build fails  
**Solution**: 
- Check Dockerfile syntax
- Verify all dependencies are included
- Check build logs: `gcloud builds log BUILD_ID`

### Deployment Failures
**Problem**: Service deployment fails  
**Solution**:
- Check service logs: `gcloud run services logs read SERVICE_NAME`
- Verify image exists: `gcloud container images list`
- Check resource limits (memory/CPU)

### Service Not Accessible
**Problem**: Cannot access deployed service  
**Solution**:
- Verify `--allow-unauthenticated` flag
- Check IAM permissions
- Verify service URL is correct

### High Costs
**Problem**: Cloud Run costs are high  
**Solution**:
- Set `--min-instances 0` to scale to zero
- Reduce `--max-instances` if not needed
- Optimize memory/CPU allocation
- Use Cloud Run pricing calculator

---

## Next Steps

After deployment:
1. **[Setup Solana-Cloud Run Integration](../04-integrate/SETUP_SOLANA_CLOUDRUN.md)** - Configure Solana integration
2. **[Monitor Services](../05-manage/MONITOR_SERVICES.md)** - Set up monitoring
3. **[Manage Costs](../05-manage/MANAGE_COSTS.md)** - Track Cloud Run costs

---

## Related Documentation

- **[Solana-Cloud Run Integration](../../integration/SOLANA_CLOUDRUN_INTEGRATION.md)** - Detailed integration architecture
- **[Containerized Services Integration](../../integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - Service integration guide

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

