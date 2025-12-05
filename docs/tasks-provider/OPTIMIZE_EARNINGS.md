# Optimize Earnings

**Goal**: Make more money by optimizing your provider node.

**Time**: 15-30 minutes  
**Prerequisites**: Provider node running

---

## Quick Start

```bash
# 1. Add SSD cache (if you have fast SSD)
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

# 2. Monitor cache performance
docker logs provider-node | grep "cache"
```

**That's it!** Faster model loading = more jobs = more money.

---

## Core Steps

### Step 1: Enable SSD Cache

**Why**: Models load 100x faster from SSD than downloading from IPFS

```bash
# Create cache directory on fast SSD (NVMe recommended)
mkdir -p /mnt/ssd/model_cache

# Restart node with cache
docker stop provider-node
docker rm provider-node

docker run -d \
  --name provider-node \
  --gpus all \
  -v /mnt/ssd/model_cache:/cache/models \
  -e SSD_CACHE_PATH=/cache/models \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest
```

**Verify**: `docker logs provider-node | grep "cache"` shows cache enabled

---

### Step 2: Monitor Cache Performance

```bash
# Check cache statistics
docker logs provider-node | grep "cache hit"

# Should see:
# - GPU cache hit rate: > 50% (good)
# - SSD cache hit rate: > 80% (good)
# - IPFS downloads: < 10% (good)
```

**Verify**: Cache hit rates are high (means faster execution)

---

### Step 3: Optimize GPU Usage

```bash
# Monitor GPU utilization
watch -n 1 nvidia-smi

# Should see:
# - GPU utilization: 80-100% (when jobs running)
# - Memory usage: Optimize based on model sizes
# - Temperature: < 85°C (safe)
```

**Verify**: GPU is being used efficiently

---

## ✅ Success Checklist

- [ ] SSD cache enabled
- [ ] Cache hit rate > 80%
- [ ] GPU utilization > 80% when jobs running
- [ ] Earnings increasing

**If all checked, you're optimized!**

---

## 🚨 If Something Fails

### "No SSD available"
- **Problem**: No fast storage for cache
- **Fix**: Use regular disk (slower but still helps)
- **Or**: Buy NVMe SSD (best performance)

### "Cache hit rate low"
- **Problem**: Not enough models cached
- **Fix**: Let node run longer (caches models over time)
- **Or**: Pre-warm popular models (see Advanced)

### "GPU utilization low"
- **Problem**: Not enough jobs or GPU too fast
- **Fix**: This is normal if demand is low
- **Check**: Monitor during peak hours

---

## 🎓 Advanced (Optional)

### Pre-warm Popular Models

```bash
# Manually download popular models to cache
# (This will be automated in future versions)

# Check which models are popular
# (Via provider dashboard or API)
```

**Why**: Have models ready = instant execution = more jobs

### Optimize GPU Memory Allocation

```bash
# Reserve GPU memory for specific models
docker run -d \
  --name provider-node \
  --gpus all \
  -e GPU_MEMORY_GB=20 \
  -e MIN_MODEL_SIZE_GB=5 \
  provider-node:latest
```

**Why**: Better memory management = more models fit = more jobs

### Use Multiple Cache Tiers

```bash
# Configure multiple cache locations
docker run -d \
  --name provider-node \
  --gpus all \
  -v /mnt/ssd/fast_cache:/cache/fast \
  -v /mnt/hdd/slow_cache:/cache/slow \
  -e FAST_CACHE_PATH=/cache/fast \
  -e SLOW_CACHE_PATH=/cache/slow \
  provider-node:latest
```

**Why**: Fast SSD for hot models, HDD for warm models

### Monitor and Alert

```bash
# Set up monitoring (Prometheus, Grafana, etc.)
# Alert on:
# - Low cache hit rate
# - High error rate
# - GPU temperature too high
# - Node down
```

**Why**: Catch issues early, maximize uptime

---

## Best Practices

### 1. Use Fast SSD (NVMe)
- **Impact**: 10-100x faster model loading
- **Cost**: $50-200 for 1TB NVMe SSD
- **ROI**: Pays for itself quickly with more jobs

### 2. Keep Popular Models in GPU
- **Impact**: Instant execution (0ms load time)
- **How**: System automatically manages this
- **Result**: More jobs = more money

### 3. Monitor Cache Hit Rate
- **Target**: > 80% SSD cache hit rate
- **Action**: If low, let node run longer to build cache
- **Result**: Faster execution = more jobs

### 4. Optimize for Your GPU
- **Small GPU (8GB)**: Focus on small models
- **Medium GPU (16-24GB)**: Handle most models
- **Large GPU (40GB+)**: Can cache multiple models

---

## Expected Improvements

### Before Optimization
- Model download: 10 seconds
- Job execution: 3 seconds
- **Total: 13 seconds per job**

### After Optimization (SSD Cache)
- Model load from SSD: 0.2 seconds
- Job execution: 3 seconds
- **Total: 3.2 seconds per job** (4x faster!)

### After Optimization (GPU Cache)
- Model already in GPU: 0 seconds
- Job execution: 3 seconds
- **Total: 3 seconds per job** (4.3x faster!)

**Result**: 4x more jobs = 4x more money!

---

## Next Steps

After optimization:
1. **[Scale Up](./SCALE_UP.md)** - Add more GPUs for even more earnings
2. **[Troubleshoot Issues](./TROUBLESHOOT.md)** - If optimization causes problems

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Simplified optimization guide

