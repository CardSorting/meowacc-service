# Providers Path - Run GPU Node

**Goal**: Get a provider node running in 10 minutes.

**Time**: 10-15 minutes  
**Prerequisites**: GPU hardware, Docker

---

## Quick Start

```bash
# 1. Check GPU
nvidia-smi

# 2. Install Docker (if needed)
curl -fsSL https://get.docker.com | sh

# 3. Run provider
docker run -d \
  --name provider-node \
  --gpus all \
  -e SOLANA_WALLET=your_wallet_path \
  provider-node:latest

# 4. Check logs
docker logs provider-node
```

**If that worked, you're done!** The node is running and accepting jobs.

---

## Core Steps (If Quick Start Didn't Work)

### Step 1: Verify Hardware and Install Docker

```bash
# Check GPU is detected
nvidia-smi

# Install Docker (if not installed)
curl -fsSL https://get.docker.com | sh
sudo usermod -aG docker $USER
# Log out and back in

# Install NVIDIA Container Toolkit (for GPU access)
distribution=$(. /etc/os-release;echo $ID$VERSION_ID)
curl -s -L https://nvidia.github.io/nvidia-docker/gpgkey | sudo apt-key add -
curl -s -L https://nvidia.github.io/nvidia-docker/$distribution/nvidia-docker.list | sudo tee /etc/apt/sources.list.d/nvidia-docker.list
sudo apt-get update && sudo apt-get install -y nvidia-container-toolkit
sudo systemctl restart docker
```

**Verify**: `docker run --rm --gpus all nvidia/cuda:11.0-base nvidia-smi` works

---

### Step 2: Start Provider Service

```bash
docker run -d \
  --name provider-node \
  --gpus all \
  -e SOLANA_WALLET=your_wallet_path \
  -e PROVIDER_NODE_ID=your_node_id \
  provider-node:latest
```

**Verify**: `docker ps` shows provider-node running

---

### Step 3: Check It's Working

```bash
# Check logs
docker logs provider-node

# Should see: "Provider node started" or similar
# And: "Listening for jobs" or "Registered on network"
```

**Verify**: Logs show node is running and accepting jobs

---

## ✅ Success Checklist

- [ ] GPU detected (`nvidia-smi` works)
- [ ] Docker installed and GPU access works
- [ ] Provider container running (`docker ps`)
- [ ] Logs show node is active and accepting jobs

**If all checked, you're done!** Everything else is optional.

---

## 🚨 If Something Fails

### "nvidia-smi: command not found"
- No NVIDIA GPU detected
- Check GPU is installed and drivers are installed
- Install NVIDIA drivers first

### "Docker: command not found"
- Install Docker: `curl -fsSL https://get.docker.com | sh`
- Add user to docker group: `sudo usermod -aG docker $USER`
- Log out and back in

### "Cannot connect to Docker daemon"
- Start Docker: `sudo systemctl start docker`
- Or: `sudo service docker start`

### "docker: Error response from daemon: could not select device driver"
- Install NVIDIA Container Toolkit (see Step 1)
- Restart Docker: `sudo systemctl restart docker`

### "Container exits immediately"
- Check logs: `docker logs provider-node`
- Check wallet path is correct
- Check environment variables are set
- Check GPU is accessible

### "No jobs being received"
- Wait a few minutes (network registration can take time)
- Check logs for connection errors
- Verify wallet has funds for transactions
- Check firewall/network settings

---

## 🎓 Advanced (Optional - Only If You Need It)

Everything below is optional. Only do this if you need it.

### Configure Model Cache
```bash
# Create cache directory
mkdir -p /mnt/ssd/model_cache

# Run with cache
docker run -d \
  --name provider-node \
  --gpus all \
  -v /mnt/ssd/model_cache:/cache/models \
  -e SSD_CACHE_PATH=/cache/models \
  provider-node:latest
```

### Register Node with Platform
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

### Monitor Performance
```bash
# Check logs in real-time
docker logs -f provider-node

# Check GPU usage
nvidia-smi

# Check container stats
docker stats provider-node
```

---

## Next Steps

After provider node is running:
1. Monitor earnings in logs
2. See full guide: [PROVIDER_NODE_SETUP.md](../../tasks/01-setup/PROVIDER_NODE_SETUP.md)
3. Optimize: [OPTIMIZE_EARNINGS.md](../../tasks-provider/OPTIMIZE_EARNINGS.md)

---

## Related Documentation

- **[Provider Setup (Full Guide)](../../tasks/01-setup/PROVIDER_NODE_SETUP.md)** - Comprehensive guide
- **[Provider Guide](../../PROVIDER_GUIDE.md)** - Complete provider documentation
- **[Tasks Provider Directory](../../tasks-provider/)** - Provider-specific tasks

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Minimal path for providers

