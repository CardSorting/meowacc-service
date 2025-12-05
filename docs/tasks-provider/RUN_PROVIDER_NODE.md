# Run Provider Node

**Goal**: Keep your provider node running 24/7 to maximize earnings.

**Time**: 5 minutes  
**Prerequisites**: Provider node already set up

---

## Quick Start

```bash
# Check if node is running
docker ps | grep provider-node

# If not running, start it
docker start provider-node

# Check logs
docker logs -f provider-node
```

**That's it!** Your node is running and accepting jobs.

---

## Core Steps

### Step 1: Keep Node Running

```bash
# Start node (if stopped)
docker start provider-node

# Or restart if needed
docker restart provider-node

# Check status
docker ps | grep provider-node
```

**Verify**: Node shows as "Up" in `docker ps`

---

### Step 2: Monitor Node Status

```bash
# Watch logs in real-time
docker logs -f provider-node

# Should see:
# - "Job received: job_123"
# - "Job completed: job_123"
# - "Payment received: 0.01 SOL"
```

**Verify**: Logs show jobs being received and completed

---

### Step 3: Check Earnings

```bash
# Check wallet balance
solana balance YOUR_WALLET_ADDRESS

# View recent transactions
solana transaction-history YOUR_WALLET_ADDRESS --limit 10
```

**Verify**: Balance increases as jobs complete

---

## ✅ Success Checklist

- [ ] Node is running (`docker ps` shows it)
- [ ] Logs show jobs being received
- [ ] Jobs are completing successfully
- [ ] Wallet balance is increasing

**If all checked, you're earning money!**

---

## 🚨 If Something Fails

### "Node stopped running"
- **Problem**: Container crashed or system rebooted
- **Fix**: `docker start provider-node`
- **Prevent**: Set up auto-start (see Advanced section)

### "No jobs being received"
- **Problem**: Node not registered or no jobs available
- **Fix**: Check logs for registration status
- **Check**: `docker logs provider-node | grep "registered"`

### "Jobs failing"
- **Problem**: GPU issue or model download problem
- **Fix**: Check logs for error messages
- **Check**: `docker logs provider-node | grep "error"`

### "No payments received"
- **Problem**: Jobs not completing or payment issue
- **Fix**: Check job completion status in logs
- **Check**: Verify wallet address is correct

---

## 🎓 Advanced (Optional)

### Auto-Start on Boot

```bash
# Make Docker start on boot
sudo systemctl enable docker

# Make container restart automatically
docker update --restart unless-stopped provider-node
```

**Why**: Node starts automatically after reboot = more uptime = more money

### Monitor GPU Usage

```bash
# Watch GPU in real-time
watch -n 1 nvidia-smi

# Should see:
# - GPU utilization: 80-100% (when running jobs)
# - Memory usage: Varies by model
# - Temperature: < 85°C (safe)
```

**Why**: Monitor performance and catch issues early

### Set Up Alerts

```bash
# Monitor logs for errors
docker logs -f provider-node | grep -i error

# Or use monitoring tools (Prometheus, Grafana, etc.)
```

**Why**: Get notified of problems immediately

### Run Multiple Nodes

```bash
# Run second node on different GPU
docker run -d \
  --name provider-node-2 \
  --gpus '"device=1"' \
  -e SOLANA_WALLET=/path/to/wallet.json \
  provider-node:latest
```

**Why**: More GPUs = more jobs = more money

---

## Best Practices

### 1. Keep Node Running 24/7
- More uptime = more jobs = more money
- Set up auto-restart (see Advanced)

### 2. Monitor Regularly
- Check logs daily
- Monitor GPU temperature
- Watch for errors

### 3. Update Regularly
- Pull latest provider node image
- Get bug fixes and improvements
- `docker pull provider-node:latest`

### 4. Backup Wallet
- Keep wallet file backed up securely
- Never share private key
- Use hardware wallet for large operations

---

## Next Steps

After node is running smoothly:
1. **[Optimize Earnings](./OPTIMIZE_EARNINGS.md)** - Make more money
2. **[Scale Up](./SCALE_UP.md)** - Add more GPUs
3. **[Troubleshoot Issues](./TROUBLESHOOT.md)** - If problems arise

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Simplified guide

