# Scale Up Your Provider Operation

**Goal**: Add more GPUs and nodes to increase earnings.

**Time**: 10-20 minutes per additional GPU  
**Prerequisites**: At least one provider node running successfully

---

## Quick Start

```bash
# Run second provider node on GPU 1
docker run -d \
  --name provider-node-2 \
  --gpus '"device=1"' \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest

# Check both nodes running
docker ps | grep provider-node
```

**That's it!** You now have 2 GPUs earning money.

---

## Core Steps

### Step 1: Add More GPUs to Same Machine

**If you have multiple GPUs in one machine:**

```bash
# List available GPUs
nvidia-smi --list-gpus

# Run node on each GPU
docker run -d \
  --name provider-node-1 \
  --gpus '"device=0"' \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest

docker run -d \
  --name provider-node-2 \
  --gpus '"device=1"' \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest

# Continue for each GPU...
```

**Verify**: `docker ps` shows all nodes running

---

### Step 2: Run Nodes on Different Machines

**If you have GPUs on different machines:**

**On Machine 1:**
```bash
docker run -d \
  --name provider-node \
  --gpus all \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest
```

**On Machine 2:**
```bash
docker run -d \
  --name provider-node \
  --gpus all \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest
```

**Verify**: Both machines show nodes running

---

### Step 3: Monitor All Nodes

```bash
# Check all nodes
docker ps | grep provider-node

# Check logs for each
docker logs provider-node-1
docker logs provider-node-2

# Check earnings (same wallet for all)
solana balance YOUR_WALLET_ADDRESS
```

**Verify**: All nodes are receiving and completing jobs

---

## ✅ Success Checklist

- [ ] Multiple nodes running
- [ ] Each node on different GPU
- [ ] All nodes registered on-chain
- [ ] All nodes receiving jobs
- [ ] Earnings increasing proportionally

**If all checked, you're scaled up!**

---

## 🚨 If Something Fails

### "GPU not available"
- **Problem**: GPU already in use or not detected
- **Fix**: Check `nvidia-smi` to see GPU status
- **Check**: `docker ps` to see which GPUs are used

### "Node not starting"
- **Problem**: Configuration issue
- **Fix**: Check logs: `docker logs provider-node-2`
- **Check**: Wallet path and environment variables

### "Nodes competing for same jobs"
- **Problem**: Multiple nodes on same wallet
- **Fix**: This is normal - they'll share jobs
- **Or**: Use different wallets if you want separate tracking

---

## 🎓 Advanced (Optional)

### Use Different Wallets Per Node

```bash
# Create separate wallet for each node
solana-keygen new --outfile ~/.solana/wallet-node-1.json
solana-keygen new --outfile ~/.solana/wallet-node-2.json

# Run nodes with different wallets
docker run -d \
  --name provider-node-1 \
  --gpus '"device=0"' \
  -e SOLANA_WALLET=/path/to/wallet-node-1.json \
  provider-node:latest

docker run -d \
  --name provider-node-2 \
  --gpus '"device=1"' \
  -e SOLANA_WALLET=/path/to/wallet-node-2.json \
  provider-node:latest
```

**Why**: Track earnings per node separately

### Load Balancing

```bash
# Configure nodes for different model types
# Node 1: Small models (fast execution)
docker run -d \
  --name provider-node-fast \
  --gpus '"device=0"' \
  -e MODEL_SIZE_LIMIT_GB=5 \
  provider-node:latest

# Node 2: Large models (slower but higher pay)
docker run -d \
  --name provider-node-large \
  --gpus '"device=1"' \
  -e MODEL_SIZE_LIMIT_GB=50 \
  provider-node:latest
```

**Why**: Optimize each GPU for different job types

### Centralized Monitoring

```bash
# Set up monitoring dashboard
# Monitor all nodes from one place
# (Prometheus, Grafana, custom dashboard)
```

**Why**: Easier to manage multiple nodes

---

## Scaling Economics

### 1 GPU
- **Capacity**: 10-20 jobs/second
- **Daily earnings**: $4,320 - $8,640 (at $0.01/job)
- **Cost**: ~$432/day (electricity)

### 4 GPUs
- **Capacity**: 40-80 jobs/second
- **Daily earnings**: $17,280 - $34,560
- **Cost**: ~$1,728/day
- **Profit**: $15,552 - $32,832/day

### 10 GPUs
- **Capacity**: 100-200 jobs/second
- **Daily earnings**: $43,200 - $86,400
- **Cost**: ~$4,320/day
- **Profit**: $38,880 - $82,080/day

**Note**: Actual earnings depend on demand and utilization.

---

## Best Practices

### 1. Start Small
- Get 1-2 GPUs working perfectly first
- Then scale up gradually
- Learn from each addition

### 2. Monitor Each Node
- Check logs regularly
- Monitor GPU usage
- Track earnings per node

### 3. Optimize Before Scaling
- Make sure single node is optimized
- Then replicate optimization to all nodes
- Don't scale broken setups

### 4. Use Same Wallet (Usually)
- Easier to track total earnings
- Simpler management
- Unless you need separate tracking

---

## Next Steps

After scaling:
1. **[Optimize Earnings](./OPTIMIZE_EARNINGS.md)** - Optimize all nodes
2. **[Troubleshoot Issues](./TROUBLESHOOT.md)** - If scaling causes problems

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Simplified scaling guide

