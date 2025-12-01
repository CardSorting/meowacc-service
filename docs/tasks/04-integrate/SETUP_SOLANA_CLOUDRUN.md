# Setup Solana-Cloud Run Integration

**Goal**: Configure seamless coordination between Solana blockchain and Google Cloud Run.

**Time**: 45-60 minutes  
**Prerequisites**: GCP account, Solana wallet, Cloud Run service

---

## Overview

This integration enables seamless coordination between the Solana-based decentralized system and Google Cloud Run for serverless container execution.

---

## Setup Steps

### Step 1: Configure GCP

```bash
# Set GCP project
gcloud config set project YOUR_PROJECT_ID

# Enable Cloud Run API
gcloud services enable run.googleapis.com
```

**Status**: [ ] GCP configured

---

### Step 2: Deploy Cloud Run Service

```bash
# Build and deploy
gcloud run deploy inference-service \
  --source . \
  --region us-west1 \
  --allow-unauthenticated
```

**Status**: [ ] Cloud Run service deployed

---

### Step 3: Configure Integration

```python
from inference_api.integration import CloudRunAdapter

adapter = CloudRunAdapter(
    project_id="your-project-id",
    region="us-west1",
    service_name="inference-service"
)

adapter.register()
```

**Status**: [ ] Integration configured

---

## Checklist

- [ ] GCP project configured
- [ ] Cloud Run service deployed
- [ ] Integration adapter configured
- [ ] Job execution tested

---

## Related Documentation

- **[Solana-Cloud Run Integration](../../integration/SOLANA_CLOUDRUN_INTEGRATION.md)** - Detailed architecture

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

