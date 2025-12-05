# MVP Quick Reference

**One-command solutions for the minimal paths.**

---

## 👤 Users - Generate Images

```bash
pip install inference-api && python -c "from inference_api import ModelAPI; api = ModelAPI(); api.generate_image('runwayml/stable-diffusion-v1-5', 'a sunset')"
```

---

## 🖥️ Providers - Run GPU Node

```bash
curl -fsSL https://get.docker.com | sh && docker run -d --name provider-node --gpus all -e SOLANA_WALLET=your_wallet_path provider-node:latest && docker logs provider-node
```

---

## 🚀 Developers - Deploy Service

```bash
gcloud auth login && gcloud config set project YOUR_PROJECT_ID && gcloud run deploy my-service --source . --region us-central1 --allow-unauthenticated
```

---

## 🔧 Common Fixes

### Users
- **pip not found**: `python -m ensurepip --upgrade`
- **Import error**: `pip install --upgrade inference-api`

### Providers
- **Docker not found**: `curl -fsSL https://get.docker.com | sh`
- **GPU access denied**: Install NVIDIA Container Toolkit (see [02-providers/README.md](./02-providers/README.md))

### Developers
- **gcloud not found**: `brew install google-cloud-sdk` (macOS) or `curl https://sdk.cloud.google.com | bash` (Linux)
- **Permission denied**: `gcloud auth login`

---

## 🧠 How It Works (Coordination Layer)

### Job Flow
```
User → Submit Job → Queue → Provider Pulls Job → Execute → Return Result
```

### Three Queue Types
- **Priority (Express)**: 2x cost, <30s wait, urgent jobs
- **Standard (Normal)**: 1x cost, <2m wait, most jobs
- **Batch (Economy)**: 0.5x cost, best effort, bulk processing

### Provider Pull Model
- Providers **pull jobs** they want (not pushed)
- Automatic matching based on GPU, model cache, reputation
- Fair distribution through self-selection

### Payment Integration
```
Job Submitted → SOL Locked in Escrow → Job Executes → Escrow Releases to Provider
```

### Failure Handling
- Automatic retries (up to 3x)
- Timeout detection and reassignment
- Provider reputation tracking
- Circuit breaker for failing providers

**See full details**: [Coordination Layer Architecture](./COORDINATION_LAYER.md)

---

## 📚 Full Guides

- **[Users Path](./01-users/README.md)** - Complete user guide
- **[Providers Path](./02-providers/README.md)** - Complete provider guide
- **[Developers Path](./03-developers/README.md)** - Complete developer guide
- **[Coordination Layer](./COORDINATION_LAYER.md)** - Task, queue, and job coordination
- **[Payment Layers](../integration/LAYERED_PAYMENT_APPROACH.md)** - Payment system architecture

---

**Last Updated**: 2025-12-03

