# Provider Guide: How the System Works from Your Perspective

**Purpose**: This document explains how the decentralized compute cluster works from a **provider's point of view**. If you have a GPU and want to earn money by running AI inference jobs, this is your guide.

---

## What is a Provider?

A **provider** is someone who:
- Has GPU hardware (NVIDIA GPU with CUDA support)
- Runs a provider node (software that connects to the network)
- Executes AI inference jobs (image generation, text generation, etc.)
- Earns cryptocurrency (SOL) for completed jobs

**In Simple Terms**: You rent out your GPU to run AI models, and you get paid automatically when jobs complete.

---

## Why Become a Provider?

### Benefits
- **Earn Passive Income**: Make money from your GPU when it's idle
- **90% Profit Margin**: Earn $0.01-0.10 per inference, cost ~$0.001
- **Automatic**: System handles job matching, payment, everything
- **Transparent**: All payments on blockchain, no middleman
- **Flexible**: Run when you want, stop when you want

### Economics Example
**Provider with 1 RTX 4090:**
- Can handle: 10-20 inferences/second
- At 50% utilization: 5-10 inferences/second
- Per day: 432,000 - 864,000 inferences
- Revenue: $4,320 - $8,640/day (at $0.01/inference)
- Cost: ~$432/day (electricity)
- **Profit: $3,888 - $8,208/day**

**Note**: Actual earnings depend on demand, GPU type, and utilization.

---

## How It Works: Provider's View

### High-Level Flow

```
1. YOU SETUP PROVIDER NODE
   └─> Install Docker
   └─> Run provider container
   └─> Node registers on Solana blockchain
   └─> You're now available for jobs

2. DEVELOPER SUBMITS JOB
   └─> Developer wants to generate an image
   └─> Job posted to Solana blockchain
   └─> Payment held in escrow

3. SOLANA MATCHES JOB TO YOU
   └─> System finds you (matching GPU, available)
   └─> Job assigned to your provider node
   └─> You receive job notification

4. YOU EXECUTE THE JOB
   └─> Download model (if not cached)
   └─> Download input data
   └─> Run inference on your GPU
   └─> Upload result
   └─> Update job status: Completed

5. YOU GET PAID AUTOMATICALLY
   └─> Payment released from escrow
   └─> SOL sent to your wallet
   └─> Transaction recorded on blockchain
```

---

## Complete Job Execution Flow (Your Perspective)

### Step 1: Job Assignment

**What Happens:**
- Solana blockchain program matches a job to your provider node
- Your node receives a notification (via WebSocket or polling)
- Job details include:
  - Model ID (which AI model to use)
  - Input data location (IPFS CID)
  - Payment amount (how much you'll earn)
  - Timeout (how long you have)

**What You See:**
```rust
// Your provider node receives:
Job {
    job_id: "job_123",
    model_id: "runwayml/stable-diffusion-v1-5",
    input_cid: "QmXxx...",  // IPFS location
    payment: 10000000,       // 0.01 SOL (in lamports)
    timeout: 300,            // 5 minutes
}
```

**Your Node Does:**
- Accepts the job automatically
- Updates status on-chain: `Matched → InProgress`

---

### Step 2: Model Loading (The Smart Part)

**What Happens:**
Your provider node uses a **hierarchical cache system**:

```
1. Check GPU Memory (Tier 1)
   └─> Is model already loaded in GPU?
   └─> If YES: 0ms load time (instant!)
   └─> If NO: Continue to Tier 2

2. Check SSD Cache (Tier 2)
   └─> Is model saved on your SSD?
   └─> If YES: Load to GPU (50-200ms)
   └─> If NO: Continue to Tier 3

3. Download from IPFS (Tier 3)
   └─> Download model from IPFS
   └─> Save to SSD cache (for next time)
   └─> Load to GPU (1-10 seconds)
```

**Why This Matters:**
- **First time**: Download model (1-10s), save to SSD
- **Second time**: Load from SSD (50-200ms) - **100x faster!**
- **If model stays in GPU**: Instant (0ms) - **1000x faster!**

**Your Node Does:**
```rust
// Simplified flow
if model_in_gpu_memory() {
    // Already loaded - instant!
    use_cached_model();
} else if model_in_ssd_cache() {
    // Load from SSD to GPU (fast swap)
    swap_model_to_gpu();
} else {
    // Download from IPFS (first time only)
    download_from_ipfs();
    save_to_ssd_cache();
    load_to_gpu();
}
```

---

### Step 3: Input Data Download

**What Happens:**
- Job includes input data location (IPFS CID)
- Your node downloads input from IPFS
- Input is usually small (text prompt, image, etc.)
- Download is fast (seconds, not minutes)

**Your Node Does:**
```rust
// Download input data
let input_data = download_from_ipfs(&job.input_cid).await?;
// Example: {"prompt": "A beautiful sunset", "steps": 50}
```

---

### Step 4: Inference Execution

**What Happens:**
- Your GPU runs the AI model
- Model processes the input
- Generates output (image, text, etc.)
- Execution time depends on:
  - Model size (larger = slower)
  - Input complexity
  - GPU speed

**Your Node Does:**
```rust
// Run inference on GPU
let output = model.infer(input_data).await?;
// Example: Generated image (PNG bytes)
```

**Performance:**
- **Small models** (classification): < 100ms
- **Medium models** (Stable Diffusion): 2-5 seconds
- **Large models** (LLMs): 100-500ms per token

---

### Step 5: Result Upload

**What Happens:**
- Your node uploads result to IPFS
- Gets IPFS CID (content identifier)
- Result is temporary (garbage collected after 7 days)
- Upload is free (IPFS is decentralized)

**Your Node Does:**
```rust
// Upload result to IPFS
let output_cid = upload_to_ipfs(&output).await?;
// Example: "QmYyy..." (IPFS location)
```

---

### Step 6: Job Completion & Payment

**What Happens:**
- Your node updates job status on-chain: `Completed`
- Includes result IPFS CID
- Solana program releases payment from escrow
- SOL automatically sent to your wallet
- Transaction recorded on blockchain (permanent record)

**Your Node Does:**
```rust
// Complete job on-chain
program.methods
    .complete_inference_job(output_cid)
    .accounts({
        provider: your_wallet.public_key(),
        job: job_pubkey,
    })
    .rpc()
    .await?;

// Payment automatically released to your wallet
```

**What You See:**
- Job status: `Completed`
- Payment received: 0.01 SOL (or whatever the job paid)
- Transaction hash: `abc123...` (proof on blockchain)

---

## Model Caching Strategy (How You Make More Money)

### The Key to Profitability

**Cached models = faster execution = more jobs = more money**

### Cache Hierarchy

```
┌─────────────────────────────────────────┐
│  Tier 1: GPU Memory (Hot)               │
│  • 1 model at a time                    │
│  • 0ms load time                        │
│  • Full precision                       │
│  • Limited by GPU VRAM                  │
└─────────────────────────────────────────┘
              ↓ (swap out)
┌─────────────────────────────────────────┐
│  Tier 2: SSD Cache (Warm)               │
│  • 100+ models                          │
│  • 50-200ms swap time                   │
│  • Full precision                       │
│  • Limited by SSD space                 │
└─────────────────────────────────────────┘
              ↓ (download)
┌─────────────────────────────────────────┐
│  Tier 3: IPFS (Cold)                    │
│  • Unlimited models                     │
│  • 1-10s download time                   │
│  • Full precision                       │
│  • Free (decentralized)                 │
└─────────────────────────────────────────┘
```

### Best Practices

1. **Keep Popular Models in GPU**
   - Models that get frequent requests
   - Swap less popular models to SSD

2. **Use Fast SSD (NVMe)**
   - Faster swaps = faster job completion
   - More jobs = more money

3. **Monitor Cache Hit Rate**
   - High GPU cache hit rate = more profit
   - Low hit rate = optimize which models stay in GPU

4. **Pre-warm Popular Models**
   - Download popular models proactively
   - Have them ready in SSD cache

---

## Setup: Becoming a Provider

### Prerequisites
- NVIDIA GPU with CUDA support
- Linux or Windows with WSL2
- Docker installed
- Solana wallet (for receiving payments)
- Internet connection

### Quick Setup (10 minutes)

```bash
# 1. Check GPU
nvidia-smi

# 2. Install Docker (if needed)
curl -fsSL https://get.docker.com | sh

# 3. Install NVIDIA Container Toolkit
distribution=$(. /etc/os-release;echo $ID$VERSION_ID)
curl -s -L https://nvidia.github.io/nvidia-docker/gpgkey | sudo apt-key add -
curl -s -L https://nvidia.github.io/nvidia-docker/$distribution/nvidia-docker.list | sudo tee /etc/apt/sources.list.d/nvidia-docker.list
sudo apt-get update && sudo apt-get install -y nvidia-container-toolkit
sudo systemctl restart docker

# 4. Create Solana wallet (if needed)
solana-keygen new --outfile ~/.solana/provider-wallet.json

# 5. Run provider node
docker run -d \
  --name provider-node \
  --gpus all \
  -v /mnt/ssd/model_cache:/cache/models \
  -e SOLANA_WALLET=/path/to/wallet.json \
  -e SSD_CACHE_PATH=/cache/models \
  -e GPU_MEMORY_GB=24 \
  provider-node:latest

# 6. Check logs
docker logs -f provider-node
```

**That's it!** Your node is now running and accepting jobs.

---

## What You Need to Monitor

### 1. Node Status
```bash
# Check if node is running
docker ps | grep provider-node

# Check logs
docker logs -f provider-node

# Should see:
# - "Provider node registered"
# - "Job received: job_123"
# - "Job completed: job_123"
```

### 2. GPU Usage
```bash
# Monitor GPU
watch -n 1 nvidia-smi

# Should see:
# - GPU utilization: 80-100% (when running jobs)
# - Memory usage: Varies by model
# - Temperature: < 85°C (safe)
```

### 3. Earnings
```bash
# Check Solana wallet balance
solana balance YOUR_WALLET_ADDRESS

# View transaction history
solana transaction-history YOUR_WALLET_ADDRESS
```

### 4. Cache Performance
```bash
# Check cache statistics (via provider API)
curl http://localhost:8080/stats

# Should see:
# - GPU cache hit rate: > 50% (good)
# - SSD cache hit rate: > 80% (good)
# - IPFS downloads: < 10% (good)
```

---

## Common Scenarios

### Scenario 1: First Job (Model Not Cached)

**What Happens:**
1. Job assigned: "Generate image with Stable Diffusion"
2. Model not in cache → Download from IPFS (10 seconds)
3. Save to SSD cache
4. Load to GPU (200ms)
5. Download input (1 second)
6. Run inference (3 seconds)
7. Upload result (2 seconds)
8. **Total time: ~16 seconds**

**Earnings:** $0.01 (payment for job)

---

### Scenario 2: Second Job (Model in SSD Cache)

**What Happens:**
1. Job assigned: "Generate image with Stable Diffusion" (same model)
2. Model in SSD cache → Load to GPU (200ms)
3. Download input (1 second)
4. Run inference (3 seconds)
5. Upload result (2 seconds)
6. **Total time: ~6 seconds** (2.5x faster!)

**Earnings:** $0.01 (same payment, faster execution)

---

### Scenario 3: Multiple Jobs (Model Stays in GPU)

**What Happens:**
1. Job 1: Download model, run inference (16 seconds)
2. Job 2: Model already in GPU → Run inference (4 seconds)
3. Job 3: Model already in GPU → Run inference (4 seconds)
4. Job 4: Model already in GPU → Run inference (4 seconds)
5. **Average time: 7 seconds per job** (after first)

**Earnings:** $0.04 for 4 jobs (much more efficient!)

---

## Troubleshooting

### Problem: Node Not Receiving Jobs

**Check:**
1. Is node registered on-chain?
   ```bash
   # Check registration
   solana account YOUR_PROVIDER_ACCOUNT
   ```

2. Is node marked as available?
   ```bash
   # Check logs
   docker logs provider-node | grep "available"
   ```

3. Does your GPU match job requirements?
   - Jobs specify GPU type (A10, A100, RTX 4090, etc.)
   - Your GPU must match or exceed requirements

**Solution:**
- Verify registration on Solana
- Check GPU specs match job requirements
- Ensure node is online and connected

---

### Problem: Jobs Failing

**Check:**
1. GPU memory sufficient?
   ```bash
   nvidia-smi
   # Check memory usage
   ```

2. Model download failing?
   ```bash
   docker logs provider-node | grep "IPFS"
   # Check IPFS connection
   ```

3. Inference errors?
   ```bash
   docker logs provider-node | grep "error"
   # Check inference errors
   ```

**Solution:**
- Free up GPU memory
- Check internet connection (for IPFS)
- Verify model compatibility

---

### Problem: Low Earnings

**Possible Causes:**
1. Low job volume (not many jobs available)
2. Low cache hit rate (spending time downloading models)
3. GPU too slow (jobs take too long)
4. High competition (many providers, few jobs)

**Solutions:**
1. **Improve cache hit rate:**
   - Keep popular models in GPU
   - Use fast SSD for cache
   - Pre-warm popular models

2. **Optimize GPU:**
   - Use faster GPU (A100 > A10 > RTX 4090)
   - Overclock (if safe)
   - Reduce other GPU usage

3. **Run during peak hours:**
   - Monitor when jobs are most frequent
   - Run node during high-demand periods

---

## Economics: Understanding Your Costs and Revenue

### Setup Costs
- **GPU**: Already owned (or rent from cloud provider)
- **Software**: Free (open source)
- **Registration**: $0.00025 (one-time Solana transaction)
- **SSD (optional)**: $50-200 (for model cache)

### Operating Costs (Per Job)
- **Electricity**: ~$0.001 per inference (GPU power consumption)
- **Internet**: Minimal (IPFS downloads)
- **Solana fees**: $0.0005 per job (on-chain updates)
- **Total cost**: ~$0.0015 per job

### Revenue (Per Job)
- **Payment**: $0.01 - $0.10 per inference (set by market)
- **Net profit**: $0.0085 - $0.0985 per job

### Break-Even Analysis
**To break even:**
- Need to complete ~150 jobs/day (at $0.01/job)
- With 1 GPU at 50% utilization: ~216,000 jobs/day capacity
- **Very profitable at scale**

---

## Best Practices

### 1. Hardware Optimization
- **Use NVMe SSD**: Faster model swaps = more jobs
- **Adequate GPU VRAM**: 24GB+ recommended for large models
- **Stable Internet**: Fast IPFS downloads
- **Cooling**: Keep GPU temperature < 85°C

### 2. Software Optimization
- **Keep node updated**: Latest version = better performance
- **Monitor logs**: Catch issues early
- **Optimize cache**: Keep popular models in GPU
- **Use fast IPFS gateway**: Faster downloads

### 3. Operational Best Practices
- **Run 24/7**: More uptime = more jobs
- **Monitor earnings**: Track profitability
- **Scale up**: Add more GPUs for more earnings
- **Diversify**: Run multiple provider nodes

---

## Advanced: Scaling Your Provider Operation

### Multiple GPUs
```bash
# Run provider node with multiple GPUs
docker run -d \
  --name provider-node \
  --gpus '"device=0,1,2,3"' \
  -e GPU_COUNT=4 \
  provider-node:latest
```

**Benefits:**
- 4x more jobs simultaneously
- 4x more earnings
- Better cache utilization

### Multiple Nodes
```bash
# Run multiple provider nodes (different GPUs)
docker run -d --name provider-node-1 --gpus device=0 ...
docker run -d --name provider-node-2 --gpus device=1 ...
docker run -d --name provider-node-3 --gpus device=2 ...
```

**Benefits:**
- Isolate failures (one node down doesn't affect others)
- Different GPU types (serve different job types)
- Geographic distribution (lower latency)

---

## Security Considerations

### Wallet Security
- **Never share wallet private key**: Keep it secure
- **Use hardware wallet**: For large operations
- **Backup wallet**: Store backup securely
- **Monitor transactions**: Check for unexpected payments

### Node Security
- **Keep software updated**: Security patches
- **Firewall**: Only expose necessary ports
- **Monitor logs**: Check for suspicious activity
- **Use Docker**: Isolate provider node from system

---

## Getting Help

### Resources
- **Documentation**: `docs/tasks/01-setup/PROVIDER_NODE_SETUP.md`
- **Community**: Discord/Telegram (when available)
- **GitHub Issues**: Report bugs and issues
- **Logs**: `docker logs provider-node` for debugging

### Common Questions

**Q: How much can I earn?**  
A: Depends on GPU, utilization, and demand. See Economics section above.

**Q: Do I need to keep my computer on?**  
A: Yes, provider node needs to be running to accept jobs.

**Q: Can I run this on a cloud GPU?**  
A: Yes, as long as you have Docker and GPU access.

**Q: What happens if a job fails?**  
A: Payment is refunded to client. You don't get paid, but you also don't lose money.

**Q: Can I choose which jobs to accept?**  
A: Currently automatic, but you can configure preferences.

---

## Summary

**As a provider, you:**
1. Setup provider node (10 minutes)
2. Node automatically accepts jobs
3. Execute inference on your GPU
4. Get paid automatically (SOL to your wallet)
5. Profit from your GPU's idle time

**Key to success:**
- Keep popular models cached (faster execution)
- Run 24/7 (more uptime = more jobs)
- Monitor and optimize (better performance = more earnings)

**The system handles:**
- Job matching
- Payment escrow
- Model downloads
- Result uploads
- Status updates

**You handle:**
- Running the node
- Monitoring performance
- Optimizing cache
- Scaling up

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Complete provider guide

