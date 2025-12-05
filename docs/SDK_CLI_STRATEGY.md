# SDK & CLI First Strategy: Decentralized Compute Cluster

**Date**: December 4, 2025  
**Purpose**: Define SDK and CLI-first strategy for truly decentralized AI inference platform  
**Status**: ✅ Active Strategy

---

## Executive Summary

This document outlines the **SDK and CLI-first strategy** for the decentralized compute cluster. Since this is a **truly decentralized system**, there should be no centralized webapp controlling access or managing users. Instead, users interact directly with the network through:

1. **Python/TypeScript SDK** - Programmatic access
2. **CLI Tools** - Command-line interface
3. **Local Dashboards** (Optional) - Personal monitoring tools

**Key Principle**: Every user runs their own tools, connects directly to the Solana blockchain, and interacts peer-to-peer with providers. No centralized intermediary.

---

## Table of Contents

1. [Why SDK & CLI First?](#why-sdk--cli-first)
2. [Architecture Overview](#architecture-overview)
3. [Core Components](#core-components)
4. [SDK Strategy](#sdk-strategy)
5. [CLI Strategy](#cli-strategy)
6. [Local Dashboard Strategy](#local-dashboard-strategy)
7. [User Workflows](#user-workflows)
8. [Provider Workflows](#provider-workflows)
9. [Developer Experience](#developer-experience)
10. [Implementation Roadmap](#implementation-roadmap)
11. [Migration from Centralized Approach](#migration-from-centralized-approach)

---

## Why SDK & CLI First?

### Problems with Centralized Webapp

❌ **Contradicts Decentralization**
- Single point of failure
- Centralized user management
- Requires trust in webapp operator
- Can be censored or shut down

❌ **Unnecessary Intermediary**
- Users can interact directly with blockchain
- Webapp adds latency and complexity
- Extra hosting costs
- Privacy concerns (user data stored centrally)

❌ **Not Scalable**
- Webapp becomes bottleneck
- Requires ongoing maintenance
- Database becomes central authority
- Goes against blockchain philosophy

### Benefits of SDK & CLI Approach

✅ **Truly Decentralized**
- No central authority
- Direct blockchain interaction
- Peer-to-peer job matching
- Cannot be shut down

✅ **Maximum Privacy**
- No user data stored centrally
- Wallets managed locally
- Jobs submitted directly to blockchain
- Results retrieved from IPFS

✅ **Better Developer Experience**
- Integrate directly into applications
- No API rate limits
- No account registration
- Works offline (after model cached)

✅ **Lower Costs**
- No webapp hosting fees
- No database costs
- No centralized infrastructure
- Just blockchain transaction fees

✅ **More Resilient**
- No single point of failure
- Cannot be censored
- Self-sovereign operation
- Global accessibility

---

## Architecture Overview

### Decentralized Architecture (SDK/CLI First)

```
┌─────────────────────────────────────────────────────────────────┐
│                        USER LAYER                                │
│  Every user runs their own tools locally                        │
│                                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐         │
│  │  Python SDK  │  │   CLI Tool   │  │Local Dashboard│         │
│  │  (embedded)  │  │  (terminal)  │  │   (browser)  │         │
│  └──────────────┘  └──────────────┘  └──────────────┘         │
│         │                   │                   │               │
└─────────┼───────────────────┼───────────────────┼───────────────┘
          │                   │                   │
          └───────────────────┴───────────────────┘
                              │
                              ▼
          ┌───────────────────────────────────────┐
          │     SOLANA BLOCKCHAIN (PUBLIC)        │
          │     • Job Registry                    │
          │     • Provider Registry               │
          │     • Payment Escrow                  │
          │     • Model Registry                  │
          │     No central operator required      │
          └───────────────────────────────────────┘
                              │
          ┌───────────────────┴───────────────────┐
          │                                       │
          ▼                                       ▼
┌──────────────────┐                  ┌──────────────────┐
│  PROVIDER NODES  │                  │  IPFS NETWORK    │
│  (Decentralized) │                  │  (Decentralized) │
│  • GPU Compute   │◄─────────────────┤  • Model Storage │
│  • Anyone can    │                  │  • Job Data      │
│    run a node    │                  │  • Results       │
└──────────────────┘                  └──────────────────┘
```

### Key Differences from Centralized Approach

| Aspect | Centralized (❌) | Decentralized (✅) |
|--------|-----------------|-------------------|
| **User Access** | Through webapp | Through local SDK/CLI |
| **Authentication** | Webapp login | Local wallet |
| **Job Submission** | Webapp → Coordinator → Blockchain | SDK → Blockchain directly |
| **User Data** | Stored in webapp database | Stored locally only |
| **Wallet** | Managed by webapp | Managed by user |
| **Single Point of Failure** | Yes (webapp) | No |
| **Censorship Resistant** | No | Yes |
| **Privacy** | Limited | Maximum |

---

## Core Components

### 1. Python SDK (Primary Interface)

**Purpose**: Programmatic access for developers

```python
from inference_api import ModelAPI

# SDK manages everything locally
api = ModelAPI()  # Creates local wallet if needed

# Submit directly to blockchain
result = api.generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a sunset over mountains'
)
```

**Key Features**:
- ✅ Local wallet management
- ✅ Direct Solana blockchain interaction
- ✅ IPFS integration
- ✅ Job status tracking
- ✅ Provider discovery
- ✅ Payment handling
- ✅ Model caching

### 2. CLI Tool (Command-Line Interface)

**Purpose**: Terminal-based interaction for users

```bash
# Initialize (creates local wallet)
inference-cli init

# Submit job
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a sunset over mountains" \
  --output sunset.png

# Check status
inference-cli status <job-id>

# List jobs
inference-cli jobs list

# Check wallet
inference-cli wallet balance
```

**Key Features**:
- ✅ All SDK features via CLI
- ✅ Interactive mode
- ✅ Batch processing
- ✅ Configuration management
- ✅ Provider management (for providers)

### 3. Local Dashboard (Optional)

**Purpose**: Personal monitoring tool (runs locally)

```bash
# Start local dashboard
inference-cli dashboard

# Opens browser to localhost:8080
# Shows your jobs, wallet, history
# No data sent to external servers
```

**Key Features**:
- ✅ Runs locally (localhost only)
- ✅ No external dependencies
- ✅ Real-time updates from blockchain
- ✅ Wallet management UI
- ✅ Job history
- ✅ Provider status

### 4. Provider CLI (For GPU Providers)

**Purpose**: Run and manage GPU provider nodes

```bash
# Start provider node
inference-cli provider start \
  --gpu A100 \
  --wallet ~/.inference_api/provider_wallet.json

# Monitor earnings
inference-cli provider stats

# Manage models
inference-cli provider models list
inference-cli provider models cache <model-id>
```

---

## SDK Strategy

### SDK Architecture

```
inference-api (Python Package)
├── client.py           # Main ModelAPI class
├── wallet.py           # Local wallet management
├── solana.py           # Blockchain interaction
├── ipfs.py             # IPFS interaction
├── models.py           # Model management
├── jobs.py             # Job management
├── providers.py        # Provider discovery
└── exceptions.py       # Error handling
```

### SDK Features by Priority

#### Phase 1: Core Features (MVP)
1. ✅ Local wallet creation and management
2. ✅ Direct job submission to Solana
3. ✅ Job status polling
4. ✅ Result retrieval from IPFS
5. ✅ Basic error handling

#### Phase 2: Enhanced Features
6. Local job history cache (SQLite)
7. Provider discovery and selection
8. Retry logic and timeouts
9. Batch job submission
10. Webhooks for job completion

#### Phase 3: Advanced Features
11. Model preloading
12. Cost estimation
13. Provider reputation tracking
14. Advanced caching strategies
15. Multi-wallet support

### SDK Installation & Setup

```bash
# Install SDK
pip install inference-api

# First run creates local configuration
python -c "from inference_api import ModelAPI; ModelAPI()"

# Configuration stored at:
# ~/.inference_api/
# ├── wallet.json          # Your wallet (KEEP PRIVATE)
# ├── config.json          # SDK configuration
# └── jobs.db              # Local job history (SQLite)
```

### SDK Configuration

```python
# ~/.inference_api/config.json
{
  "solana_rpc_url": "https://api.mainnet-beta.solana.com",
  "ipfs_gateway": "https://ipfs.io",
  "default_queue": "standard",
  "output_dir": "~/inference_outputs",
  "cache_models": true,
  "auto_retry": true,
  "max_retries": 3
}
```

### SDK Usage Patterns

#### Pattern 1: Simple Synchronous

```python
from inference_api import ModelAPI

api = ModelAPI()
result = api.generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a cat in space'
)
result.save('output.png')
```

#### Pattern 2: Asynchronous with Polling

```python
api = ModelAPI()

# Submit job
job_id = api.submit_job(
    model='runwayml/stable-diffusion-v1-5',
    parameters={'prompt': 'a cat in space'}
)

# Poll for status
while True:
    status = api.get_job_status(job_id)
    if status.is_complete:
        result = status.result
        break
    time.sleep(5)
```

#### Pattern 3: Batch Processing

```python
api = ModelAPI()

# Submit multiple jobs
jobs = []
for prompt in prompts:
    job_id = api.submit_job(
        model='runwayml/stable-diffusion-v1-5',
        parameters={'prompt': prompt},
        queue_type='batch'  # Cheaper for bulk
    )
    jobs.append(job_id)

# Wait for all to complete
results = api.wait_for_jobs(jobs, timeout=3600)
```

#### Pattern 4: Webhook Integration

```python
api = ModelAPI()

# Submit with webhook
job_id = api.submit_job(
    model='runwayml/stable-diffusion-v1-5',
    parameters={'prompt': 'a cat in space'},
    webhook_url='https://myapp.com/job-complete'
)

# Your server receives POST when job completes
```

---

## CLI Strategy

### CLI Architecture

```
inference-cli (Command-Line Tool)
├── main.rs             # Main CLI entry point (Rust)
├── commands/
│   ├── init.rs         # Initialize local setup
│   ├── generate.rs     # Submit jobs
│   ├── status.rs       # Check job status
│   ├── wallet.rs       # Wallet management
│   ├── provider.rs     # Provider operations
│   └── dashboard.rs    # Start local dashboard
├── config/
│   └── manager.rs      # Configuration management
└── utils/
    ├── blockchain.rs   # Blockchain interaction
    └── display.rs      # Terminal UI
```

### CLI Commands

#### Core Commands

```bash
# Initialize
inference-cli init
# Creates local configuration and wallet

# Generate image
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a beautiful sunset" \
  --output sunset.png \
  --queue standard

# Check job status
inference-cli status <job-id>

# List jobs
inference-cli jobs list
inference-cli jobs list --status completed
inference-cli jobs list --limit 10

# Cancel job
inference-cli jobs cancel <job-id>
```

#### Wallet Commands

```bash
# Check balance
inference-cli wallet balance

# Get address
inference-cli wallet address

# Export public key
inference-cli wallet export

# Fund wallet (testnet)
inference-cli wallet airdrop 2  # 2 SOL
```

#### Provider Commands

```bash
# Start provider
inference-cli provider start \
  --gpu A100 \
  --wallet ~/.inference_api/provider_wallet.json \
  --min-price 0.01

# Check earnings
inference-cli provider earnings

# List cached models
inference-cli provider models

# Provider stats
inference-cli provider stats
```

#### Configuration Commands

```bash
# View config
inference-cli config show

# Set config
inference-cli config set solana_rpc_url https://api.mainnet-beta.solana.com

# Reset config
inference-cli config reset
```

#### Dashboard Command

```bash
# Start local dashboard
inference-cli dashboard
# Opens browser to http://localhost:8080
# All data stays local
```

### CLI Interactive Mode

```bash
# Start interactive mode
inference-cli

> generate --model runwayml/stable-diffusion-v1-5 --prompt "a cat"
Submitting job...
Job ID: abc123
Status: pending

> status abc123
Status: running
Provider: provider-xyz
Progress: 50%

> status abc123
Status: completed
Result: ~/inference_outputs/abc123.png

> exit
```

---

## Local Dashboard Strategy

### Purpose

The local dashboard is a **personal monitoring tool** that runs on the user's machine. It's NOT a centralized webapp - it's like a fancy terminal UI that happens to use a browser.

### Key Principles

1. **Runs Locally**: `localhost:8080` only
2. **No External Servers**: All data from blockchain/IPFS
3. **Optional**: CLI works without it
4. **Personal**: Shows only your data
5. **No Auth**: Already authenticated by being on localhost

### Dashboard Architecture

```
Local Dashboard (Electron or Tauri app)
├── Backend (Rust/Node.js)
│   ├── Blockchain reader
│   ├── IPFS reader
│   └── Local job cache
└── Frontend (React/Svelte)
    ├── Job history
    ├── Wallet status
    ├── Provider list
    └── Model browser
```

### Dashboard Features

#### View 1: Jobs Dashboard
```
╔══════════════════════════════════════════════════════════╗
║                    My Inference Jobs                     ║
╠══════════════════════════════════════════════════════════╣
║ Job ID         │ Model        │ Status    │ Cost        ║
╟────────────────┼──────────────┼───────────┼─────────────╢
║ abc123...      │ SD v1.5      │ Completed │ 0.01 SOL    ║
║ def456...      │ SDXL         │ Running   │ 0.02 SOL    ║
║ ghi789...      │ SD v1.5      │ Pending   │ 0.01 SOL    ║
╚════════════════╧══════════════╧═══════════╧═════════════╝

[Submit New Job] [Refresh] [Export CSV]
```

#### View 2: Wallet Dashboard
```
╔══════════════════════════════════════════════════════════╗
║                      My Wallet                           ║
╠══════════════════════════════════════════════════════════╣
║ Address: 7xK9...mN2p                                     ║
║ Balance: 5.43 SOL                                        ║
║ Spent Today: 0.15 SOL                                    ║
║ Total Jobs: 47                                           ║
╠══════════════════════════════════════════════════════════╣
║ Recent Transactions                                      ║
║ • 0.01 SOL to provider-abc (2 min ago)                   ║
║ • 0.02 SOL to provider-def (15 min ago)                  ║
╚══════════════════════════════════════════════════════════╝

[Fund Wallet] [Export Key] [View on Solscan]
```

#### View 3: Provider Browser
```
╔══════════════════════════════════════════════════════════╗
║                  Available Providers                     ║
╠══════════════════════════════════════════════════════════╣
║ Provider       │ GPU    │ Models Cached │ Price/Job     ║
╟────────────────┼────────┼───────────────┼───────────────╢
║ provider-abc   │ A100   │ 15            │ 0.01 SOL      ║
║ provider-def   │ H100   │ 23            │ 0.02 SOL      ║
║ provider-ghi   │ A10G   │ 8             │ 0.005 SOL     ║
╚════════════════╧════════╧═══════════════╧═══════════════╝

[Filter by GPU] [Sort by Price] [Refresh]
```

### Starting Dashboard

```bash
# Method 1: CLI
inference-cli dashboard

# Method 2: Standalone app
./inference-dashboard

# Opens browser to http://localhost:8080
# All data queried from blockchain and local cache
```

---

## User Workflows

### Workflow 1: First-Time User (Complete Setup)

```bash
# Step 1: Install SDK
pip install inference-api

# Step 2: Initialize (creates wallet)
python -c "from inference_api import ModelAPI; api = ModelAPI()"
# Output: Wallet created at ~/.inference_api/wallet.json
#         Public key: 7xK9...mN2p
#         Balance: 0 SOL

# Step 3: Fund wallet
# Visit https://faucet.solana.com (testnet)
# Or transfer SOL to wallet address (mainnet)

# Step 4: Generate first image
python << EOF
from inference_api import ModelAPI
api = ModelAPI()
result = api.generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a beautiful sunset'
)
print(f"Image saved to: {result.path}")
EOF

# DONE! No account creation, no webapp, no intermediary
```

### Workflow 2: Using CLI

```bash
# Install CLI
cargo install inference-cli
# or: brew install inference-cli

# Initialize
inference-cli init

# Fund wallet
inference-cli wallet address  # Get address
# Fund it from exchange or faucet

# Generate image
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a cat in space" \
  --output cat.png

# Check status
inference-cli jobs list
```

### Workflow 3: Integrating into Application

```python
# app.py - Your web application
from flask import Flask, request, jsonify
from inference_api import ModelAPI

app = Flask(__name__)
api = ModelAPI()  # Uses local wallet

@app.route('/generate', methods=['POST'])
def generate():
    prompt = request.json['prompt']
    
    # Submit directly to blockchain
    job_id = api.submit_job(
        model='runwayml/stable-diffusion-v1-5',
        parameters={'prompt': prompt}
    )
    
    return jsonify({'job_id': job_id})

@app.route('/status/<job_id>')
def status(job_id):
    status = api.get_job_status(job_id)
    return jsonify(status)

# Your app interacts directly with blockchain
# No centralized API to call
```

---

## Provider Workflows

### Workflow 1: Starting a Provider Node

```bash
# Install provider software
cargo install inference-provider
# or: docker pull inference/provider

# Initialize provider
inference-cli provider init

# Start provider
inference-cli provider start \
  --gpu A100 \
  --wallet ~/.inference_api/provider_wallet.json \
  --cache-dir /mnt/ssd/models \
  --min-price 0.01

# Provider registers on blockchain
# Starts accepting jobs automatically
```

### Workflow 2: Docker Provider

```bash
# Run provider in Docker
docker run -d \
  --name inference-provider \
  --gpus all \
  -v ~/.inference_api:/root/.inference_api \
  -v /mnt/ssd/models:/models \
  inference/provider:latest \
  --min-price 0.01

# Provider runs 24/7, earns SOL automatically
```

### Workflow 3: Monitoring Provider

```bash
# Check earnings
inference-cli provider earnings
# Today: 2.45 SOL
# This Week: 15.32 SOL
# Total: 156.78 SOL

# Check jobs processed
inference-cli provider stats
# Jobs Completed: 1,234
# Success Rate: 99.2%
# Avg Response Time: 1.2s

# View cached models
inference-cli provider models
# runwayml/stable-diffusion-v1-5 (2.1 GB)
# stabilityai/stable-diffusion-xl-base-1.0 (6.5 GB)
```

---

## Developer Experience

### DX Goals

1. **Zero Configuration**: Works out of the box
2. **No Account Creation**: Just install and use
3. **Local-First**: Everything runs locally
4. **Blockchain Abstracted**: Don't need to know Solana
5. **Progressive Enhancement**: Start simple, add features as needed

### Example: Complete Beginner Experience

```python
# install
pip install inference-api

# use (that's it!)
from inference_api import ModelAPI
result = ModelAPI().generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a sunset'
)
result.save('sunset.png')

# On first run:
# ✓ Wallet created automatically
# ✓ Free testnet funds requested
# ✓ Job submitted to blockchain
# ✓ Result retrieved from IPFS
# ✓ Image saved locally
```

### Example: Advanced Developer

```python
from inference_api import ModelAPI, Config

# Custom configuration
config = Config(
    solana_rpc_url='https://api.mainnet-beta.solana.com',
    wallet_path='/secure/location/wallet.json',
    preferred_providers=['provider-abc', 'provider-def'],
    cache_models=True,
    timeout=300
)

api = ModelAPI(config=config)

# Advanced usage
result = api.generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a sunset',
    queue_type='priority',
    max_cost=0.05,  # Don't spend more than 0.05 SOL
    webhook='https://myapp.com/complete',
    metadata={'user_id': '123', 'session': 'abc'}
)
```

---

## Implementation Roadmap

### Phase 1: Core SDK (Weeks 1-4)

**Goal**: Basic SDK that works end-to-end

1. ✅ Local wallet management
2. ✅ Solana blockchain interaction
3. ✅ Job submission to blockchain
4. ✅ Job status polling
5. ✅ IPFS result retrieval
6. ✅ Basic error handling
7. ✅ Model registry lookup
8. ✅ Payment escrow handling

**Deliverable**: Working Python SDK that submits jobs and gets results

### Phase 2: CLI Tool (Weeks 5-6)

**Goal**: Command-line interface for all SDK features

1. Basic commands (init, generate, status, wallet)
2. Configuration management
3. Job history
4. Provider commands
5. Interactive mode
6. Pretty terminal output

**Deliverable**: Fully functional CLI tool

### Phase 3: Local Dashboard (Weeks 7-8)

**Goal**: Optional local UI for monitoring

1. Electron/Tauri app setup
2. Job history view
3. Wallet management
4. Provider browser
5. Real-time updates
6. Export/import features

**Deliverable**: Local dashboard application

### Phase 4: Provider Tools (Weeks 9-10)

**Goal**: Tools for running provider nodes

1. Provider CLI commands
2. Docker images
3. Monitoring dashboard
4. Auto-scaling support
5. Model caching strategies

**Deliverable**: Complete provider toolkit

### Phase 5: Advanced Features (Weeks 11-12)

**Goal**: Polish and advanced capabilities

1. Batch processing
2. Webhooks
3. Cost optimization
4. Provider selection algorithms
5. Advanced caching
6. Multi-wallet support

**Deliverable**: Production-ready SDK ecosystem

---

## Migration from Centralized Approach

### What to Archive/Mark as Legacy

1. **Django Webapp Investigation** → Move to `docs/legacy/webapp/`
2. **Webapp Quickstart** → Archive
3. **User Management Docs** → Not needed (local wallets)
4. **API Authentication Docs** → Not needed (blockchain auth)

### What to Keep

1. **Coordinator Service** → Still needed for model resolution
2. **Provider Node** → Core component
3. **Solana Program** → Core component
4. **IPFS Integration** → Core component

### Updated Architecture

```
OLD (Centralized):
Developer → Webapp → Coordinator → Solana → Provider

NEW (Decentralized):
Developer → SDK → Solana → Provider
                 ↓
              Coordinator (only for model resolution)
```

### Migration Steps

1. ✅ Create this strategy document
2. ✅ Update main README
3. ✅ Create CLI documentation
4. ✅ Move webapp docs to legacy
5. ✅ Update PROJECT_FLOW.md
6. ✅ Update all getting-started guides
7. ✅ Implement Phase 1 (Core SDK)

---

## Conclusion

### Why This Approach is Better

1. **Truly Decentralized**: No central authority or single point of failure
2. **Privacy-Preserving**: All user data stays local
3. **Censorship-Resistant**: Cannot be shut down
4. **Lower Costs**: No webapp hosting or database fees
5. **Better UX**: Simpler for developers (no account creation)
6. **More Scalable**: No central bottleneck
7. **Aligns with Philosophy**: Blockchain-native approach

### Success Metrics

- ✅ Anyone can use SDK without creating account
- ✅ Anyone can run provider node independently
- ✅ All jobs submitted directly to blockchain
- ✅ No centralized database storing user data
- ✅ System works even if coordinator goes down (for cached models)
- ✅ CLI provides all features SDK provides
- ✅ Local dashboard is optional, not required

### Next Steps

1. **Implement Phase 1**: Core SDK with wallet, blockchain, and IPFS
2. **Write SDK Documentation**: Comprehensive guides and examples
3. **Build CLI Tool**: Rust-based CLI wrapping SDK functionality
4. **Update All Docs**: Remove references to centralized webapp
5. **Test End-to-End**: Verify decentralized flow works completely

---

**Last Updated**: December 4, 2025  
**Status**: ✅ Active Strategy  
**Next Action**: Begin Phase 1 implementation


