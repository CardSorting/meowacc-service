# Deploy Containerized Services

**Goal**: Deploy ComfyUI, AIDreamBees, and optionally Workflow Editor as containerized services.

**Time**: 30-45 minutes  
**Prerequisites**: Services integrated, Docker configured

---

## Overview

Deploy containerized services (ComfyUI, AIDreamBees, and optionally Workflow Editor) to production using Docker or container orchestration.

**Deployment Options:**
- **Docker/Docker Compose** - Self-hosted deployment (this guide)
- **Google Cloud Run** - Serverless container hosting (see [Deploy to Cloud Run](./DEPLOY_TO_CLOUDRUN.md))
- **Kubernetes** - Container orchestration (future)

**Note**: Workflow Editor is optional - deploy only if you need visual workflow editing.

---

## Deployment Steps

### Step 1: Build Images

```bash
# Build ComfyUI
docker build -t comfyui:latest -f Dockerfile.comfyui .

# Build AIDreamBees
docker build -t aidreambees:latest -f Dockerfile.aidreambees .

# Build Workflow Editor (Optional)
docker build \
  --build-arg VITE_API_BASE_URL=https://yourdomain.com \
  -t workflow-editor:latest \
  -f /path/to/workflow-editor/Dockerfile \
  /path/to/workflow-editor
```

**Status**: [ ] Images built

---

### Step 2: Deploy with Docker Compose

```bash
docker-compose up -d
```

**Status**: [ ] Services deployed

---

### Step 3: Verify Deployment

```bash
# Check ComfyUI
curl http://localhost:8188/api/v1/system_stats

# Check AIDreamBees
curl http://localhost:8000/api/health

# Check Workflow Editor (if deployed)
curl http://localhost:3000/health
```

**Status**: [ ] Deployment verified

---

## Checklist

- [ ] Images built (ComfyUI, AIDreamBees, Workflow Editor optional)
- [ ] Services deployed
- [ ] Health checks passing
- [ ] Services registered with platform
- [ ] Workflow Editor configured (if using)

---

## Alternative Deployment Methods

### Google Cloud Run (Recommended for Production)

For serverless container hosting with automatic scaling:

**[Deploy to Cloud Run](./DEPLOY_TO_CLOUDRUN.md)** - Complete Cloud Run deployment guide

**Benefits:**
- Automatic scaling (scale to zero)
- Pay only for execution time
- High availability
- Easy integration with GCP services

---

## Related Documentation

- **[Deploy to Cloud Run](./DEPLOY_TO_CLOUDRUN.md)** - Cloud Run deployment guide ⭐
- **[Integrate ComfyUI](../04-integrate/INTEGRATE_COMFYUI.md)** - Integration guide
- **[Integrate Workflow Editor](../04-integrate/INTEGRATE_WORKFLOW_EDITOR.md)** - Optional frontend integration
- **[Containerized Services Integration](../../integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - Detailed guide

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

