# Deploy Containerized Services

**Goal**: Deploy ComfyUI and AIDreamBees as containerized services.

**Time**: 30-45 minutes  
**Prerequisites**: Services integrated, Docker configured

---

## Overview

Deploy containerized services (ComfyUI, AIDreamBees) to production using Docker or container orchestration.

---

## Deployment Steps

### Step 1: Build Images

```bash
# Build ComfyUI
docker build -t comfyui:latest -f Dockerfile.comfyui .

# Build AIDreamBees
docker build -t aidreambees:latest -f Dockerfile.aidreambees .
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
```

**Status**: [ ] Deployment verified

---

## Checklist

- [ ] Images built
- [ ] Services deployed
- [ ] Health checks passing
- [ ] Services registered with platform

---

## Related Documentation

- **[Integrate ComfyUI](../04-integrate/INTEGRATE_COMFYUI.md)** - Integration guide
- **[Containerized Services Integration](../../integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - Detailed guide

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

