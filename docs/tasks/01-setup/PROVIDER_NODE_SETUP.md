# Provider Node Setup

**Goal**: Set up a provider node to contribute GPU resources to the network.

**Time**: 30-45 minutes  
**Prerequisites**: GPU hardware, Docker installed

---

## Overview

Provider nodes contribute GPU resources to the decentralized network and earn rewards for executing inference jobs.

---

## Step-by-Step Setup

### Step 1: Verify Hardware

```bash
# Check GPU availability
nvidia-smi

# Verify CUDA
nvcc --version
```

**Status**: [ ] Hardware verified

---

### Step 2: Install Dependencies

```bash
# Install Docker
curl -fsSL https://get.docker.com | sh

# Install NVIDIA Container Toolkit
distribution=$(. /etc/os-release;echo $ID$VERSION_ID)
curl -s -L https://nvidia.github.io/nvidia-docker/gpgkey | sudo apt-key add -
curl -s -L https://nvidia.github.io/nvidia-docker/$distribution/nvidia-docker.list | sudo tee /etc/apt/sources.list.d/nvidia-docker.list

sudo apt-get update && sudo apt-get install -y nvidia-container-toolkit
sudo systemctl restart docker
```

**Status**: [ ] Dependencies installed

---

### Step 3: Register Provider Node

```python
from inference_api.provider import ProviderNode

node = ProviderNode(
    gpu_type="A100",
    gpu_count=1,
    memory_gb=80,
    region="us-west-1"
)

node.register()
```

**Status**: [ ] Node registered

---

### Step 4: Start Provider Service

```bash
docker run -d \
  --name provider-node \
  --gpus all \
  -e PROVIDER_NODE_ID=your_node_id \
  -e SOLANA_WALLET=your_wallet_path \
  provider-node:latest
```

**Status**: [ ] Provider service started

---

## Checklist

- [ ] Hardware verified
- [ ] Dependencies installed
- [ ] Node registered
- [ ] Provider service running
- [ ] Node accepting jobs

---

## Related Documentation

- **[Environment Configuration](./ENVIRONMENT_CONFIG.md)** - Provider configuration

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

