# Integrate AIDreamBees

**Goal**: Integrate AIDreamBees as a whitelabel server for workflow management.

**Time**: 30-45 minutes  
**Prerequisites**: Docker installed, environment configured

---

## Overview

AIDreamBees provides a Django-based whitelabel server for managing workflows, user interfaces, and API endpoints.

**Role**: User-facing whitelabel server

---

## Integration Steps

### Step 1: Build Docker Image

```bash
docker build -f Dockerfile.aidreambees -t aidreambees:latest .
```

**Status**: [ ] Image built

---

### Step 2: Run Container

```bash
docker run -d \
  --name aidreambees \
  -p 8000:8000 \
  -e DATABASE_URL=postgresql://... \
  aidreambees:latest
```

**Status**: [ ] Container running

---

### Step 3: Register Service

```python
from inference_api.services import register_service

register_service(
    name="aidreambees",
    endpoint="http://localhost:8000",
    type="whitelabel_server",
    capabilities=["workflow_management", "user_interface", "api"]
)
```

**Status**: [ ] Service registered

---

## Checklist

- [ ] Image built
- [ ] Container running
- [ ] Service registered
- [ ] Integration tested

---

## Related Documentation

- **[Containerized Services Integration](../../integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - Detailed guide

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

