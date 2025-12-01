# Integrate ComfyUI

**Goal**: Integrate ComfyUI as a containerized service for advanced image generation workflows.

**Time**: 30-45 minutes  
**Prerequisites**: Docker installed, environment configured

---

## Overview

ComfyUI provides advanced node-based workflows for Stable Diffusion. This guide shows how to integrate it as a containerized service.

**Role**: Inference engine for complex visual AI workflows

---

## Step-by-Step Integration

### Step 1: Prepare Docker Environment

```bash
# Verify Docker is installed
docker --version

# Verify Docker is running
docker ps
```

**Status**: [ ] Docker ready

---

### Step 2: Create Dockerfile

Create `Dockerfile.comfyui`:

```dockerfile
FROM python:3.10-slim

# Install dependencies
RUN apt-get update && apt-get install -y \
    git \
    && rm -rf /var/lib/apt/lists/*

# Install ComfyUI
WORKDIR /app
RUN git clone https://github.com/comfyanonymous/ComfyUI.git .

# Install Python dependencies
RUN pip install -r requirements.txt

# Expose API port
EXPOSE 8188

# Run ComfyUI in headless mode
CMD ["python", "main.py", "--listen", "0.0.0.0"]
```

**Status**: [ ] Dockerfile created

---

### Step 3: Build Docker Image

```bash
docker build -f Dockerfile.comfyui -t comfyui:latest .
```

**Status**: [ ] Image built

---

### Step 4: Run ComfyUI Container

```bash
docker run -d \
  --name comfyui \
  -p 8188:8188 \
  -v $(pwd)/models:/app/models \
  -v $(pwd)/output:/app/output \
  comfyui:latest
```

**Status**: [ ] Container running

---

### Step 5: Verify ComfyUI API

```bash
# Test API endpoint
curl http://localhost:8188/api/v1/system_stats
```

**Status**: [ ] API verified

---

### Step 6: Register with Platform

```python
from inference_api.services import register_service

register_service(
    name="comfyui",
    endpoint="http://localhost:8188",
    type="inference_engine",
    capabilities=["image_generation", "workflow_execution"]
)
```

**Status**: [ ] Service registered

---

## Integration with Platform

### Using ComfyUI in Functions

```python
from inference_api import app
from inference_api.services import get_service

@app.function()
def generate_with_comfyui(prompt: str, workflow: dict):
    """Generate image using ComfyUI workflow"""
    comfyui = get_service("comfyui")
    
    # Execute workflow
    result = comfyui.execute_workflow(workflow)
    
    return result
```

**Status**: [ ] Integration in function complete

---

### Workflow Execution

```python
# Define ComfyUI workflow
workflow = {
    "prompt": "A sunset over the ocean",
    "model": "runwayml/stable-diffusion-v1-5",
    "steps": 50,
    "width": 512,
    "height": 512
}

# Execute via service
comfyui = get_service("comfyui")
result = comfyui.execute_workflow(workflow)
```

**Status**: [ ] Workflow execution tested

---

## Container Orchestration

### Docker Compose

Create `docker-compose.yml`:

```yaml
version: '3.8'

services:
  comfyui:
    build:
      context: .
      dockerfile: Dockerfile.comfyui
    ports:
      - "8188:8188"
    volumes:
      - ./models:/app/models
      - ./output:/app/output
    environment:
      - COMFYUI_API_KEY=${COMFYUI_API_KEY}
    restart: unless-stopped
```

**Status**: [ ] Docker Compose configured

---

### Start with Docker Compose

```bash
docker-compose up -d
```

**Status**: [ ] Services started

---

## Integration Checklist

- [ ] Docker environment ready
- [ ] Dockerfile created
- [ ] Docker image built
- [ ] Container running
- [ ] API endpoint verified
- [ ] Service registered with platform
- [ ] Integration tested in function
- [ ] Workflow execution verified

---

## Troubleshooting

### Container Won't Start
**Problem**: Container fails to start  
**Solution**:
- Check Docker logs: `docker logs comfyui`
- Verify port 8188 is available
- Check volume mounts are correct

### API Not Accessible
**Problem**: Cannot access ComfyUI API  
**Solution**:
- Verify container is running: `docker ps`
- Check port mapping: `docker port comfyui`
- Test localhost: `curl http://localhost:8188/api/v1/system_stats`

### Service Registration Failed
**Problem**: Cannot register service  
**Solution**:
- Verify endpoint is accessible
- Check API key configuration
- Verify service type is correct

---

## Next Steps

After integration:
1. **[Integrate AIDreamBees](./INTEGRATE_AIDREAMBEES.md)** - Integrate whitelabel server
2. **[Deploy Containerized Services](../03-deploy/DEPLOY_CONTAINERIZED_SERVICES.md)** - Deploy to production
3. **[Setup Payment System](./SETUP_PAYMENT_SYSTEM.md)** - Configure payment coordination

---

## Related Documentation

- **[Containerized Services Integration](../../integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - Detailed integration guide
- **[Container Orchestrator](../../architecture/CONTAINER_ORCHESTRATOR.md)** - Orchestration architecture

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

