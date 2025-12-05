# Inference CLI - Command-Line Tool

**Purpose**: Complete command-line interface for the decentralized AI inference platform  
**Date**: December 4, 2025  
**Status**: ✅ Specification Complete

---

## Overview

The Inference CLI is a **command-line tool** that provides full access to the decentralized compute cluster without requiring a centralized webapp or API. All operations interact directly with the Solana blockchain and IPFS network.

**Key Principles**:
- 🔐 Local wallet management
- ⛓️ Direct blockchain interaction
- 🌐 Peer-to-peer operation
- 🚫 No centralized servers
- 🎯 Simple, intuitive commands

---

## Installation

### From Package Manager

```bash
# macOS
brew install inference-cli

# Linux (cargo)
cargo install inference-cli

# From source
git clone https://github.com/decentralized-compute/cli
cd cli
cargo build --release
sudo mv target/release/inference-cli /usr/local/bin/
```

### Verify Installation

```bash
inference-cli --version
# Output: inference-cli 0.1.0
```

---

## Quick Start

```bash
# Initialize (creates local wallet and config)
inference-cli init

# Check wallet balance
inference-cli wallet balance

# Fund wallet (testnet)
inference-cli wallet airdrop 2

# Generate your first image
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a beautiful sunset over mountains" \
  --output sunset.png

# Check job status
inference-cli jobs list

# Start local dashboard
inference-cli dashboard
```

---

## Commands Reference

### Core Commands

#### `init` - Initialize Local Setup

Creates local configuration and wallet.

```bash
inference-cli init

# Options:
--network <mainnet|devnet>  # Solana network (default: devnet)
--wallet-path <path>         # Custom wallet location
--config-path <path>         # Custom config location
```

**Output**:
```
✓ Created configuration at ~/.inference_api/config.json
✓ Created wallet at ~/.inference_api/wallet.json
✓ Public key: 7xK9nM2pQrVbXz8Y4HsJkL3wR6TaGcNu5vPqSx1D2EfM

Next steps:
1. Fund your wallet: inference-cli wallet address
2. Generate your first image: inference-cli generate --help
```

#### `generate` - Submit Inference Job

Submit an AI inference job to the network.

```bash
inference-cli generate \
  --model <model-id> \
  --prompt <text> \
  --output <file>

# Options:
--model <id>              # Model ID (e.g., runwayml/stable-diffusion-v1-5)
--prompt <text>           # Text prompt
--output <file>           # Output file path
--queue <priority|standard|batch>  # Queue type (default: standard)
--width <pixels>          # Image width (default: 512)
--height <pixels>         # Image height (default: 512)
--steps <number>          # Inference steps (default: 50)
--guidance <float>        # Guidance scale (default: 7.5)
--negative-prompt <text>  # Negative prompt
--wait                    # Wait for job to complete (default: true)
--no-wait                 # Submit and return immediately
--webhook <url>           # Webhook URL for completion notification
```

**Examples**:

```bash
# Basic usage
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a cat wearing a space suit"

# Advanced options
inference-cli generate \
  --model stabilityai/stable-diffusion-xl-base-1.0 \
  --prompt "a futuristic city at night" \
  --negative-prompt "blurry, low quality" \
  --width 1024 \
  --height 1024 \
  --steps 50 \
  --queue priority \
  --output city.png

# Submit without waiting
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a sunset" \
  --no-wait
```

**Output** (with --wait):
```
Submitting job to blockchain...
✓ Job ID: 8f4e2c1a-9b3d-4e6f-a7c8-1d2e3f4a5b6c
✓ Status: pending
⏳ Queue position: 3
⏳ Estimated wait: 45 seconds

Matched to provider-abc123 (A100)
⚡ Status: running
⏱️  Progress: 50% (25/50 steps)

✓ Completed in 32 seconds
✓ Result saved to: ~/inference_outputs/8f4e2c1a.png
💰 Cost: 0.015 SOL
```

---

### Job Management Commands

#### `jobs list` - List Jobs

List your submitted jobs.

```bash
inference-cli jobs list

# Options:
--status <pending|running|completed|failed|cancelled>
--limit <number>          # Max number of jobs (default: 50)
--offset <number>         # Offset for pagination
--format <table|json|csv> # Output format (default: table)
```

**Output**:
```
┌─────────────┬────────────┬───────────┬─────────┬──────────┐
│ Job ID      │ Model      │ Status    │ Cost    │ Created  │
├─────────────┼────────────┼───────────┼─────────┼──────────┤
│ 8f4e2c1a... │ SD v1.5    │ Completed │ 0.015   │ 2m ago   │
│ 7d3c1b2a... │ SDXL       │ Running   │ 0.025   │ 15m ago  │
│ 6c2b1a9e... │ SD v1.5    │ Pending   │ 0.015   │ 1h ago   │
└─────────────┴────────────┴───────────┴─────────┴──────────┘

Total: 147 jobs | Completed: 142 | Failed: 3 | Running: 2
```

#### `jobs status` - Check Job Status

Check the status of a specific job.

```bash
inference-cli jobs status <job-id>

# Options:
--watch                   # Watch for updates (refresh every 5s)
--format <text|json>      # Output format
```

**Output**:
```
Job: 8f4e2c1a-9b3d-4e6f-a7c8-1d2e3f4a5b6c
Status: completed
Model: runwayml/stable-diffusion-v1-5
Provider: provider-abc123 (A100)
Queue: standard
Cost: 0.015 SOL

Timeline:
  Submitted:  14:23:01
  Matched:    14:23:05 (4s)
  Started:    14:23:06 (5s)
  Completed:  14:23:38 (37s)

Result: ~/inference_outputs/8f4e2c1a.png
```

#### `jobs cancel` - Cancel Job

Cancel a pending or running job.

```bash
inference-cli jobs cancel <job-id>

# Notes:
# - Only works for pending/running jobs
# - Refund issued if not yet started
# - Partial refund if in progress
```

**Output**:
```
Cancelling job 8f4e2c1a...
✓ Job cancelled
💰 Refund: 0.015 SOL (full refund - job not started)
```

#### `jobs download` - Download Result

Download result from a completed job.

```bash
inference-cli jobs download <job-id> --output <file>
```

**Output**:
```
Downloading result from IPFS...
✓ Downloaded: 2.4 MB
✓ Saved to: output.png
```

---

### Wallet Commands

#### `wallet balance` - Check Balance

Check your wallet's SOL balance.

```bash
inference-cli wallet balance
```

**Output**:
```
Wallet: 7xK9nM2pQrVbXz8Y4HsJkL3wR6TaGcNu5vPqSx1D2EfM
Balance: 5.432 SOL

Spent today: 0.15 SOL (10 jobs)
Spent this week: 0.87 SOL (58 jobs)
Total lifetime: 12.45 SOL (830 jobs)
```

#### `wallet address` - Get Wallet Address

Display your wallet address (public key).

```bash
inference-cli wallet address
```

**Output**:
```
7xK9nM2pQrVbXz8Y4HsJkL3wR6TaGcNu5vPqSx1D2EfM
```

#### `wallet airdrop` - Request Testnet Funds

Request airdrop on devnet (testnet only).

```bash
inference-cli wallet airdrop <amount>

# Example:
inference-cli wallet airdrop 2  # Request 2 SOL
```

**Output**:
```
Requesting airdrop of 2 SOL...
✓ Airdrop successful
New balance: 2.0 SOL
```

#### `wallet export` - Export Wallet

Export wallet for backup or use elsewhere.

```bash
inference-cli wallet export

# Options:
--format <json|keypair>   # Export format
--output <file>           # Output file (default: stdout)
```

**⚠️ Warning**: Keep your private key secure! Never share it.

#### `wallet import` - Import Wallet

Import existing wallet.

```bash
inference-cli wallet import --file <wallet.json>

# Or from keypair:
inference-cli wallet import --keypair <base58-string>
```

---

### Provider Commands

For users running GPU provider nodes.

#### `provider start` - Start Provider Node

Start a provider node to earn SOL by processing jobs.

```bash
inference-cli provider start

# Options:
--gpu <type>              # GPU type (A100, H100, A10G, etc.)
--wallet <path>           # Provider wallet path
--min-price <sol>         # Minimum price per job
--cache-dir <path>        # Model cache directory
--max-jobs <number>       # Max concurrent jobs
--models <id1,id2,...>    # Pre-cache specific models
```

**Example**:
```bash
inference-cli provider start \
  --gpu A100 \
  --wallet ~/.inference_api/provider_wallet.json \
  --min-price 0.01 \
  --cache-dir /mnt/ssd/models \
  --max-jobs 4
```

**Output**:
```
Starting provider node...
✓ Registered on blockchain
✓ GPU detected: NVIDIA A100 (40GB)
✓ Cache directory: /mnt/ssd/models (1.5TB available)

Provider ID: provider-abc123
Wallet: 9yL4mP3qRvWbYz9X5JtKn4wS7UbHdOu6xRzTy2FgMnL
Min Price: 0.01 SOL

Status: ACTIVE
Listening for jobs...

[14:23:01] Matched to job 8f4e2c1a... (SD v1.5)
[14:23:05] Downloading model... (0%)
[14:23:45] Model cached (2.1 GB)
[14:23:46] Running inference... (50 steps)
[14:24:18] Completed! Earned 0.015 SOL
[14:24:20] Listening for jobs...
```

#### `provider stats` - Provider Statistics

View provider performance statistics.

```bash
inference-cli provider stats

# Options:
--period <today|week|month|all>
```

**Output**:
```
Provider: provider-abc123
Status: ACTIVE
Uptime: 15d 7h 32m

Performance (Last 24 hours):
  Jobs Completed: 47
  Jobs Failed: 1
  Success Rate: 97.9%
  Avg Response Time: 32.5s
  Earnings: 0.705 SOL

Performance (All Time):
  Jobs Completed: 1,234
  Jobs Failed: 12
  Success Rate: 99.0%
  Total Earnings: 18.51 SOL

Cached Models: 8
Cache Usage: 47.2 GB / 1.5 TB
```

#### `provider earnings` - View Earnings

View earnings breakdown.

```bash
inference-cli provider earnings

# Options:
--period <today|week|month|all>
--format <table|json|csv>
```

**Output**:
```
Provider Earnings

Today: 0.705 SOL (47 jobs)
This Week: 4.23 SOL (282 jobs)
This Month: 18.51 SOL (1,234 jobs)
All Time: 156.78 SOL (10,452 jobs)

Top Models (by earnings):
  1. runwayml/stable-diffusion-v1-5: 8.23 SOL (5,482 jobs)
  2. stabilityai/stable-diffusion-xl-base-1.0: 6.45 SOL (258 jobs)
  3. prompthero/openjourney: 3.12 SOL (2,080 jobs)
```

#### `provider models` - Manage Models

List and manage cached models.

```bash
# List cached models
inference-cli provider models list

# Cache a new model
inference-cli provider models cache <model-id>

# Remove a cached model
inference-cli provider models remove <model-id>

# Clear all cache
inference-cli provider models clear
```

**Output** (list):
```
Cached Models:

1. runwayml/stable-diffusion-v1-5
   Size: 2.1 GB
   Last Used: 5m ago
   Jobs: 5,482

2. stabilityai/stable-diffusion-xl-base-1.0
   Size: 6.5 GB
   Last Used: 2h ago
   Jobs: 258

Total: 8 models | 47.2 GB used | 1.5 TB available
```

---

### Configuration Commands

#### `config show` - Show Configuration

Display current configuration.

```bash
inference-cli config show
```

**Output**:
```
Configuration: ~/.inference_api/config.json

Network: devnet
Solana RPC: https://api.devnet.solana.com
IPFS Gateway: https://ipfs.io
Default Queue: standard
Output Dir: ~/inference_outputs
Auto Retry: true
Max Retries: 3
Cache Models: true
```

#### `config set` - Set Configuration

Update configuration values.

```bash
inference-cli config set <key> <value>

# Examples:
inference-cli config set network mainnet
inference-cli config set default_queue priority
inference-cli config set output_dir ~/my_images
```

#### `config reset` - Reset Configuration

Reset configuration to defaults.

```bash
inference-cli config reset

# Options:
--keep-wallet             # Keep wallet, reset config only
```

---

### Dashboard Command

#### `dashboard` - Start Local Dashboard

Start a local web dashboard for monitoring.

```bash
inference-cli dashboard

# Options:
--port <number>           # Port (default: 8080)
--no-browser              # Don't open browser automatically
```

**Output**:
```
Starting local dashboard...
✓ Server running at http://localhost:8080

Dashboard Features:
  • Job history and status
  • Wallet management
  • Provider browser
  • Model catalog
  • Cost analytics

Press Ctrl+C to stop
```

---

### Utility Commands

#### `version` - Show Version

Display CLI version.

```bash
inference-cli --version
inference-cli version
```

#### `help` - Show Help

Display help for any command.

```bash
inference-cli help
inference-cli help generate
inference-cli generate --help
```

#### `doctor` - System Check

Check system configuration and connectivity.

```bash
inference-cli doctor
```

**Output**:
```
Running system checks...

✓ Wallet found and valid
✓ Solana RPC reachable
✓ IPFS gateway reachable
✓ Blockchain synced
✓ Output directory writable
⚠ Low wallet balance (0.05 SOL)

Recommendations:
  • Fund wallet: inference-cli wallet address
```

---

## Interactive Mode

Start an interactive shell.

```bash
inference-cli

# Or:
inference-cli shell
```

**Example Session**:
```
inference-cli> help
Available commands: generate, jobs, wallet, provider, config, exit

inference-cli> generate --model runwayml/stable-diffusion-v1-5 --prompt "a cat"
Submitting job...
✓ Job ID: abc123
✓ Status: completed
✓ Result: ~/inference_outputs/abc123.png

inference-cli> wallet balance
Balance: 5.432 SOL

inference-cli> jobs list
┌──────────┬──────────┬───────────┬───────┐
│ Job ID   │ Model    │ Status    │ Cost  │
├──────────┼──────────┼───────────┼───────┤
│ abc123   │ SD v1.5  │ Completed │ 0.015 │
└──────────┴──────────┴───────────┴───────┘

inference-cli> exit
```

---

## Batch Processing

Process multiple jobs from a file.

### Batch File Format (YAML)

```yaml
# batch.yml
jobs:
  - model: runwayml/stable-diffusion-v1-5
    prompt: "a sunset over mountains"
    output: sunset.png
    
  - model: runwayml/stable-diffusion-v1-5
    prompt: "a cat in space"
    output: cat.png
    queue: priority
    
  - model: stabilityai/stable-diffusion-xl-base-1.0
    prompt: "a futuristic city"
    output: city.png
    width: 1024
    height: 1024
```

### Run Batch

```bash
inference-cli batch --file batch.yml

# Options:
--concurrent <number>     # Max concurrent jobs (default: 5)
--wait                    # Wait for all to complete
--report <file>           # Save report to file
```

**Output**:
```
Processing batch: 3 jobs

[1/3] Submitting "a sunset over mountains"... ✓ abc123
[2/3] Submitting "a cat in space"... ✓ def456
[3/3] Submitting "a futuristic city"... ✓ ghi789

Waiting for jobs to complete...

[abc123] ✓ Completed (32s)
[def456] ✓ Completed (28s)
[ghi789] ✓ Completed (45s)

Batch complete!
  Total: 3 jobs
  Completed: 3
  Failed: 0
  Total Cost: 0.055 SOL
  Total Time: 45s

Results saved to:
  - sunset.png
  - cat.png
  - city.png
```

---

## Environment Variables

Configure CLI behavior via environment variables.

```bash
# Solana network
export SOLANA_NETWORK=mainnet  # or devnet

# Solana RPC URL
export SOLANA_RPC_URL=https://api.mainnet-beta.solana.com

# IPFS gateway
export IPFS_GATEWAY=https://ipfs.io

# Wallet path
export INFERENCE_WALLET=~/.inference_api/wallet.json

# Config path
export INFERENCE_CONFIG=~/.inference_api/config.json

# Output directory
export INFERENCE_OUTPUT_DIR=~/inference_outputs

# Default queue type
export INFERENCE_DEFAULT_QUEUE=standard
```

---

## Configuration File

The CLI stores configuration at `~/.inference_api/config.json`.

```json
{
  "version": "0.1.0",
  "network": "devnet",
  "solana_rpc_url": "https://api.devnet.solana.com",
  "ipfs_gateway": "https://ipfs.io",
  "wallet_path": "~/.inference_api/wallet.json",
  "output_dir": "~/inference_outputs",
  "default_queue": "standard",
  "auto_retry": true,
  "max_retries": 3,
  "cache_models": true,
  "timeout": 300,
  "preferred_providers": [],
  "webhook_url": null
}
```

---

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Configuration error |
| 3 | Wallet error |
| 4 | Network error |
| 5 | Job error |
| 6 | Payment error |
| 7 | Timeout |

---

## Examples & Recipes

### Recipe 1: Generate Multiple Variations

```bash
# Generate 4 variations of a prompt
for i in {1..4}; do
  inference-cli generate \
    --model runwayml/stable-diffusion-v1-5 \
    --prompt "a sunset over mountains, variation $i" \
    --output "sunset_$i.png"
done
```

### Recipe 2: Monitor Provider Earnings

```bash
# Watch earnings in real-time
watch -n 5 'inference-cli provider earnings'
```

### Recipe 3: Auto-Retry Failed Jobs

```bash
# List failed jobs and retry
inference-cli jobs list --status failed --format json | \
  jq -r '.jobs[].id' | \
  while read job_id; do
    inference-cli jobs retry $job_id
  done
```

### Recipe 4: Export Job History

```bash
# Export all completed jobs to CSV
inference-cli jobs list \
  --status completed \
  --limit 1000 \
  --format csv > jobs_history.csv
```

---

## Troubleshooting

### Issue: "Wallet not found"

```bash
# Solution: Initialize
inference-cli init
```

### Issue: "Insufficient funds"

```bash
# Solution: Fund wallet
inference-cli wallet address
# Then transfer SOL to that address
```

### Issue: "Job timeout"

```bash
# Solution: Check network status
inference-cli doctor

# Or retry with longer timeout
inference-cli config set timeout 600
```

### Issue: "IPFS unreachable"

```bash
# Solution: Use different gateway
inference-cli config set ipfs_gateway https://cloudflare-ipfs.com
```

---

## Security Best Practices

1. **Protect Wallet**: Never share `wallet.json`
2. **Backup Wallet**: Store safely offline
3. **Use Devnet First**: Test on devnet before mainnet
4. **Monitor Spending**: Check `wallet balance` regularly
5. **Set Spending Limits**: Use `--max-cost` parameter
6. **Verify Transactions**: Check on Solscan/Solana Explorer

---

## Getting Help

```bash
# General help
inference-cli help

# Command-specific help
inference-cli generate --help

# Check system status
inference-cli doctor

# Interactive mode
inference-cli shell
```

**Community**:
- Discord: https://discord.gg/inference-network
- GitHub: https://github.com/decentralized-compute/cli
- Docs: https://docs.inference.network

---

**Last Updated**: December 4, 2025  
**CLI Version**: 0.1.0  
**Status**: ✅ Specification Complete


