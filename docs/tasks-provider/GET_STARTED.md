# Get Started as a Provider

**Goal**: Get your provider node running and earning money in 10 minutes.

**Time**: 10-15 minutes  
**Prerequisites**: NVIDIA GPU, Linux/Windows with WSL2

---

## Quick Start

```bash
# 1. Check GPU works
nvidia-smi

# 2. Install Docker (if needed)
curl -fsSL https://get.docker.com | sh

# 3. Create wallet (if needed)
solana-keygen new --outfile ~/.solana/provider-wallet.json

# 4. Run provider node
docker run -d \
  --name provider-node \
  --gpus all \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest

# 5. Check it's working
docker logs provider-node
```

**If you see "Provider node registered" in the logs, you're done!** Your node is now accepting jobs and earning money.

---

## Core Steps (If Quick Start Didn't Work)

### Step 1: Verify GPU and Install Docker

```bash
# Check GPU
nvidia-smi

# Install Docker (if not installed)
curl -fsSL https://get.docker.com | sh
sudo usermod -aG docker $USER
# Log out and back in

# Install NVIDIA Container Toolkit (for GPU access in Docker)
distribution=$(. /etc/os-release;echo $ID$VERSION_ID)
curl -s -L https://nvidia.github.io/nvidia-docker/gpgkey | sudo apt-key add -
curl -s -L https://nvidia.github.io/nvidia-docker/$distribution/nvidia-docker.list | sudo tee /etc/apt/sources.list.d/nvidia-docker.list
sudo apt-get update && sudo apt-get install -y nvidia-container-toolkit
sudo systemctl restart docker
```

**Verify**: `docker run --rm --gpus all nvidia/cuda:11.0-base nvidia-smi` shows your GPU

---

### Step 2: Create Solana Wallet

```bash
# Create new wallet (if you don't have one)
solana-keygen new --outfile ~/.solana/provider-wallet.json

# Save the public key (you'll need this)
solana-keygen pubkey ~/.solana/provider-wallet.json

# Fund wallet with SOL (for transaction fees)
# Get some SOL from an exchange or faucet
solana balance ~/.solana/provider-wallet.json
```

**Verify**: Wallet exists and has some SOL (0.1 SOL is enough to start)

---

### Step 3: Start Provider Node

```bash
# Run provider node
docker run -d \
  --name provider-node \
  --gpus all \
  -e SOLANA_WALLET=/path/to/wallet.json \
  -e PROVIDER_NODE_ID=your_node_id \
  provider-node:latest
```

**Verify**: `docker ps` shows provider-node running

---

### Step 4: Check It's Working

```bash
# Check logs
docker logs provider-node

# Should see:
# - "Provider node starting..."
# - "Provider node registered on-chain"
# - "Waiting for jobs..."
```

**Verify**: Logs show node is registered and waiting for jobs

---

## ✅ Success Checklist

- [ ] GPU detected (`nvidia-smi` works)
- [ ] Docker installed and GPU access works
- [ ] Solana wallet created and funded
- [ ] Provider node running
- [ ] Logs show "Provider node registered"

**If all checked, you're earning!** Your node will automatically accept jobs and you'll get paid.

---

## 🚨 If Something Fails

### "nvidia-smi: command not found"
- **Problem**: No NVIDIA GPU or drivers not installed
- **Fix**: Install NVIDIA drivers first
- **Check**: `lspci | grep -i nvidia` to see if GPU is detected

### "Docker: command not found"
- **Problem**: Docker not installed
- **Fix**: Run `curl -fsSL https://get.docker.com | sh`
- **Then**: `sudo usermod -aG docker $USER` and log out/in

### "Cannot connect to Docker daemon"
- **Problem**: Docker service not running
- **Fix**: `sudo systemctl start docker`
- **Check**: `sudo systemctl status docker`

### "docker: Error response from daemon: could not select device driver"
- **Problem**: NVIDIA Container Toolkit not installed
- **Fix**: Install NVIDIA Container Toolkit (see Step 1)
- **Then**: `sudo systemctl restart docker`

### "Container exits immediately"
- **Problem**: Configuration issue
- **Fix**: Check logs: `docker logs provider-node`
- **Check**: Wallet path is correct, wallet has SOL

### "Provider node not registering"
- **Problem**: Solana connection issue
- **Fix**: Check internet connection
- **Check**: Wallet has SOL for registration fee
- **Check**: Solana RPC endpoint is accessible

---

## 🎓 Advanced (Optional - Only If You Need It)

Everything below is optional. Only do this if you need it.

### Configure Model Cache (For Better Performance)

```bash
# Create SSD cache directory
mkdir -p /mnt/ssd/model_cache

# Run with cache
docker run -d \
  --name provider-node \
  --gpus all \
  -v /mnt/ssd/model_cache:/cache/models \
  -e SSD_CACHE_PATH=/cache/models \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest
```

**Why**: Faster model loading = more jobs = more money

### Set Custom GPU Memory Limit

```bash
# If you want to reserve GPU memory for other tasks
docker run -d \
  --name provider-node \
  --gpus all \
  -e GPU_MEMORY_GB=20 \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest
```

### Run on Specific GPU

```bash
# If you have multiple GPUs
docker run -d \
  --name provider-node \
  --gpus '"device=0"' \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest
```

---

## Next Steps

After your node is running:
1. **[Run Provider Node](./RUN_PROVIDER_NODE.md)** - Keep it running 24/7 for maximum earnings
2. **[Optimize Earnings](./OPTIMIZE_EARNINGS.md)** - Make more money with caching
3. **[Troubleshoot Issues](./TROUBLESHOOT.md)** - If something goes wrong

---

## Related Documentation

- **[Provider Guide](../PROVIDER_GUIDE.md)** - Complete guide to how everything works
- **[Full Setup Guide](../tasks/01-setup/PROVIDER_NODE_SETUP.md)** - Comprehensive setup (if you need more details)

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Simplified - start here

