# Troubleshoot Provider Issues

**Goal**: Fix common problems quickly and get back to earning.

**Time**: 5-15 minutes per issue  
**Prerequisites**: Provider node set up

---

## Quick Diagnosis

```bash
# 1. Check if node is running
docker ps | grep provider-node

# 2. Check logs for errors
docker logs provider-node | grep -i error

# 3. Check GPU status
nvidia-smi

# 4. Check wallet balance
solana balance YOUR_WALLET_ADDRESS
```

**Most problems are visible in logs!**

---

## Common Problems & Fixes

### Problem: Node Not Running

**Symptoms:**
- `docker ps` doesn't show provider-node
- No logs appearing

**Fix:**
```bash
# Start the node
docker start provider-node

# Or recreate if needed
docker run -d \
  --name provider-node \
  --gpus all \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest
```

**Verify**: `docker ps` shows node running

---

### Problem: Node Not Receiving Jobs

**Symptoms:**
- Node is running but no jobs
- Logs show "Waiting for jobs..." but nothing happens

**Check:**
```bash
# 1. Is node registered?
docker logs provider-node | grep "registered"

# 2. Is node marked as available?
docker logs provider-node | grep "available"

# 3. Check GPU matches job requirements
nvidia-smi
```

**Fix:**
```bash
# Re-register node
docker restart provider-node

# Check registration on-chain
# (Via Solana explorer or CLI)
```

**Verify**: Logs show "Provider node registered"

---

### Problem: Jobs Failing

**Symptoms:**
- Jobs received but failing
- Logs show error messages

**Check:**
```bash
# Check error logs
docker logs provider-node | grep -i error

# Common errors:
# - "Out of memory" → GPU memory issue
# - "Model download failed" → IPFS connection issue
# - "Inference failed" → Model compatibility issue
```

**Fix by Error Type:**

**Out of Memory:**
```bash
# Reduce GPU memory allocation
docker stop provider-node
docker rm provider-node

docker run -d \
  --name provider-node \
  --gpus all \
  -e GPU_MEMORY_GB=20 \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest
```

**Model Download Failed:**
```bash
# Check internet connection
ping 8.8.8.8

# Check IPFS gateway
curl https://ipfs.io/ipfs/QmYwAPJzv5CZsnA625s3Xf2nemtYgPpHdWEz79ojWnPbdG

# Restart node (retries download)
docker restart provider-node
```

**Inference Failed:**
```bash
# Check GPU drivers
nvidia-smi

# Check CUDA version
nvcc --version

# Update provider node image
docker pull provider-node:latest
docker restart provider-node
```

**Verify**: Jobs complete successfully

---

### Problem: No Payments Received

**Symptoms:**
- Jobs completing but no SOL in wallet
- Wallet balance not increasing

**Check:**
```bash
# 1. Check job completion status
docker logs provider-node | grep "completed"

# 2. Check wallet address is correct
docker logs provider-node | grep "wallet"

# 3. Check recent transactions
solana transaction-history YOUR_WALLET_ADDRESS --limit 10
```

**Fix:**
```bash
# Verify wallet path is correct
docker exec provider-node cat /path/to/wallet.json

# Check wallet has correct public key
solana-keygen pubkey /path/to/wallet.json

# If wrong, recreate node with correct wallet
docker stop provider-node
docker rm provider-node

docker run -d \
  --name provider-node \
  --gpus all \
  -e SOLANA_WALLET=/correct/path/to/wallet.json \
  provider-node:latest
```

**Verify**: Wallet balance increases after job completion

---

### Problem: GPU Not Detected

**Symptoms:**
- "No GPU available" error
- Node can't access GPU

**Check:**
```bash
# Check GPU is detected
nvidia-smi

# Check Docker GPU access
docker run --rm --gpus all nvidia/cuda:11.0-base nvidia-smi
```

**Fix:**
```bash
# Install NVIDIA Container Toolkit
distribution=$(. /etc/os-release;echo $ID$VERSION_ID)
curl -s -L https://nvidia.github.io/nvidia-docker/gpgkey | sudo apt-key add -
curl -s -L https://nvidia.github.io/nvidia-docker/$distribution/nvidia-docker.list | sudo tee /etc/apt/sources.list.d/nvidia-docker.list
sudo apt-get update && sudo apt-get install -y nvidia-container-toolkit
sudo systemctl restart docker

# Test again
docker run --rm --gpus all nvidia/cuda:11.0-base nvidia-smi
```

**Verify**: `nvidia-smi` works inside Docker

---

### Problem: High GPU Temperature

**Symptoms:**
- GPU temperature > 85°C
- Thermal throttling
- Jobs running slowly

**Check:**
```bash
# Monitor temperature
watch -n 1 nvidia-smi
```

**Fix:**
```bash
# Improve cooling
# - Clean GPU fans
# - Improve case airflow
# - Reduce ambient temperature
# - Lower GPU power limit (if needed)

# Set power limit (example: 80% of max)
sudo nvidia-smi -pl 200  # Adjust based on your GPU
```

**Verify**: Temperature < 85°C under load

---

### Problem: Low Cache Hit Rate

**Symptoms:**
- Many IPFS downloads
- Slow job execution
- Low earnings

**Check:**
```bash
# Check cache statistics
docker logs provider-node | grep "cache hit"

# Should see:
# - GPU cache hit rate: > 50%
# - SSD cache hit rate: > 80%
```

**Fix:**
```bash
# Enable SSD cache (if not already)
docker stop provider-node
docker rm provider-node

mkdir -p /mnt/ssd/model_cache

docker run -d \
  --name provider-node \
  --gpus all \
  -v /mnt/ssd/model_cache:/cache/models \
  -e SSD_CACHE_PATH=/cache/models \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest

# Let node run longer to build cache
# Cache builds over time as models are used
```

**Verify**: Cache hit rate improves over time

---

## Advanced Troubleshooting

### Check Node Registration on-Chain

```bash
# Query Solana for provider account
solana account YOUR_PROVIDER_ACCOUNT_PUBKEY

# Should show provider account exists and is active
```

### Check Job Status

```bash
# View recent jobs from logs
docker logs provider-node | grep "job"

# Check job status on-chain
# (Via Solana explorer or API)
```

### Debug Mode

```bash
# Run node with verbose logging
docker run -d \
  --name provider-node \
  --gpus all \
  -e LOG_LEVEL=debug \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest

# Check detailed logs
docker logs -f provider-node
```

---

## Getting More Help

### Check Documentation
- **[Provider Guide](../PROVIDER_GUIDE.md)** - Complete guide
- **[Get Started](./GET_STARTED.md)** - Setup guide

### Check Logs
```bash
# Full logs
docker logs provider-node

# Error logs only
docker logs provider-node | grep -i error

# Recent logs
docker logs --tail 100 provider-node
```

### Community Support
- GitHub Issues (when available)
- Discord/Telegram (when available)
- Documentation wiki

---

## Prevention Tips

### 1. Monitor Regularly
- Check logs daily
- Monitor GPU temperature
- Watch for errors

### 2. Keep Updated
- Pull latest provider node image
- Update GPU drivers
- Keep system updated

### 3. Backup Configuration
- Save wallet securely
- Document your setup
- Keep logs for reference

### 4. Test Before Scaling
- Get one node working perfectly
- Then replicate to more nodes
- Don't scale broken setups

---

## Quick Reference

| Problem | Quick Fix |
|---------|-----------|
| Node not running | `docker start provider-node` |
| No jobs | `docker restart provider-node` |
| Jobs failing | Check logs: `docker logs provider-node \| grep error` |
| No payments | Check wallet address in logs |
| GPU not detected | Install NVIDIA Container Toolkit |
| High temperature | Improve cooling, reduce power limit |
| Low cache hit | Enable SSD cache, let run longer |

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Troubleshooting guide ready

