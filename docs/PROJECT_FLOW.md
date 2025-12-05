# Project Flow: Decentralized Compute Cluster

**Purpose**: This document explains the exact flow of the project as it currently stands. It provides a clear, high-level view of how everything works together.

---

## What This Project Is

A **truly decentralized AI inference platform** that:
- **No centralized webapp** - Users interact via SDK/CLI directly with blockchain
- Runs on Solana blockchain (on-chain orchestration)
- Integrates directly with HuggingFace and CivitAI (zero-setup model import)
- Uses IPFS for storage (decentralized)
- Peer-to-peer job matching (no intermediary)
- Costs 90% less than Modal ($0.01-0.10 vs $0.10-1.00 per inference)

**In Simple Terms**: Install SDK or CLI, connect directly to the Solana blockchain, submit jobs that get matched peer-to-peer with GPU providers. No centralized server, no intermediary, no single point of failure.

---

## High-Level Architecture (Decentralized)

```
┌─────────────────────────────────────────────────────────────────┐
│                    USER LAYER (Local)                            │
│  Everyone runs their own tools locally                          │
│                                                                  │
│  ┌────────────────┐  ┌────────────────┐  ┌─────────────────┐  │
│  │  SDK (Python)  │  │  CLI Tool      │  │ Local Dashboard │  │
│  │  Embedded in   │  │  Command-line  │  │ (Optional)      │  │
│  │  your app      │  │  interface     │  │ Runs on         │  │
│  │                │  │                │  │ localhost       │  │
│  └────────────────┘  └────────────────┘  └─────────────────┘  │
│         │                    │                     │            │
└─────────┼────────────────────┼─────────────────────┼────────────┘
          │                    │                     │
          └────────────────────┴─────────────────────┘
                               │
                               ▼
          ┌────────────────────────────────────────┐
          │   SOLANA BLOCKCHAIN (Public, On-Chain) │
          │   • Job Registry                       │
          │   • Provider Registry                  │
          │   • Payment Escrow                     │
          │   • Model Registry                     │
          │   • Job Matching (On-Chain)            │
          │                                        │
          │   No central operator required         │
          └────────────────────────────────────────┘
                               │
          ┌────────────────────┴────────────────────┐
          │                                         │
          ▼                                         ▼
┌──────────────────────┐                  ┌──────────────────────┐
│  PROVIDER NETWORK    │                  │  STORAGE LAYER       │
│  (Decentralized)     │◄─────────────────┤  (Decentralized)     │
│                      │                  │                      │
│  • GPU Nodes         │                  │  • IPFS Network      │
│  • Anyone can run    │                  │  • Model Storage     │
│  • Registered        │                  │  • Job Data          │
│    on-chain          │                  │  • Results           │
└──────────────────────┘                  └──────────────────────┘
          │
          ▼
┌──────────────────────┐
│  COORDINATOR         │
│  (Model Resolution)  │
│  • HuggingFace API   │
│  • CivitAI API       │
│  • IPFS Upload       │
│  • On-chain Registry │
└──────────────────────┘

Note: Coordinator only used for NEW models not yet on IPFS
Existing models: Direct from IPFS to providers
```

---

## Core Components

### 1. SDK (Python/TypeScript) - PRIMARY INTERFACE
**Location**: `sdk/python/`  
**Purpose**: User's primary tool for interacting with the network
- **Direct blockchain interaction** (no centralized API)
- Local wallet management (you control your keys)
- Job submission to Solana
- Job status polling from blockchain
- Result retrieval from IPFS
- Provider discovery
- Model browsing

**Usage**:
```python
from inference_api import ModelAPI
api = ModelAPI()  # Creates local wallet
result = api.generate_image(model='...', prompt='...')
```

### 2. CLI Tool - COMMAND-LINE INTERFACE
**Location**: To be built (Rust)  
**Purpose**: Command-line access to all SDK features
- All SDK features via CLI commands
- Provider node management
- Local dashboard launcher
- Configuration management

**Usage**:
```bash
inference-cli generate --model ... --prompt ...
inference-cli provider start --gpu A100
```

### 3. Solana Program (On-Chain Orchestration)
**Location**: `programs/gpu-cluster/`  
**Purpose**: Public smart contract that orchestrates everything
- Job matching (match jobs to providers)
- Payment escrow (hold payments until job completes)
- Model registry (track models on-chain)
- State management (track job status)
- **No central operator** - runs autonomously on Solana

### 4. Provider Nodes (Decentralized GPU Network)
**Location**: `provider-node/`  
**Purpose**: GPU compute nodes that execute inference
- Download models from IPFS
- Cache models in GPU memory
- Execute inference jobs
- Upload results to IPFS
- Update job status on-chain
- **Anyone can run** a provider node

### 5. Coordinator Service (Model Resolution Only)
**Location**: `coordinator/`  
**Purpose**: Helper service for NEW models not yet on IPFS
- Fetches models from HuggingFace/CivitAI
- Uploads to IPFS
- Registers models on-chain
- **Only used for first-time model imports**
- Could be run by anyone (decentralized)

### 6. Local Dashboard (Optional Personal Tool)
**Location**: To be built (Electron/Tauri)  
**Purpose**: Optional local monitoring tool
- Runs on **localhost only**
- Shows your jobs, wallet, history
- No data sent to external servers
- Just a fancy UI for the CLI

---

## End-to-End Flow: User Request to Result (Decentralized)

### Flow 1: Simple Inference (First Time - Model Not Cached)

```
1. USER (LOCAL COMPUTER)
   └─> Installs SDK: pip install inference-api
   └─> Runs code:
       from inference_api import ModelAPI
       api = ModelAPI()  # Creates local wallet automatically
       result = api.generate_image("runwayml/stable-diffusion-v1-5", "a sunset")

2. SDK (LOCAL) - CHECKS MODEL REGISTRY
   └─> Connects to Solana blockchain RPC
   └─> Queries on-chain model registry
   └─> Model not found in registry
   └─> Calls coordinator (only for NEW models)

3. COORDINATOR - RESOLVES MODEL (One-time, for NEW models)
   └─> Fetches from HuggingFace API
   └─> Downloads model files
   └─> Uploads to IPFS (decentralized storage)
   └─> Gets IPFS CID (content identifier)
   └─> Registers model on Solana chain (public registry)
   └─> Returns model_id to SDK

4. SDK (LOCAL) - SUBMITS JOB TO BLOCKCHAIN
   └─> Creates local escrow transaction (using local wallet)
   └─> Uploads input data to IPFS
   └─> Submits job transaction to Solana blockchain
   └─> Job appears on-chain (public, anyone can see)
   └─> Job status: Posted

5. SOLANA PROGRAM (ON-CHAIN) - AUTOMATIC MATCHING
   └─> Smart contract scans available providers (registered on-chain)
   └─> Finds providers with matching GPU
   └─> Checks provider's cached model list
   └─> Selects best provider (has model cached, good reputation)
   └─> Assigns job to provider (on-chain assignment)
   └─> Job status: Matched → InProgress

6. PROVIDER (DECENTRALIZED GPU NODE) - EXECUTES
   └─> Monitors blockchain for assigned jobs
   └─> Sees job assignment
   └─> Downloads model from IPFS (if not cached)
   └─> Loads model into GPU memory
   └─> Caches model for future jobs
   └─> Downloads input from IPFS
   └─> Runs inference
   └─> Uploads result to IPFS
   └─> Updates job status on blockchain: Completed
   └─> Payment automatically released from escrow (on-chain)

7. SDK (LOCAL) - RETRIEVES RESULT
   └─> Polls job status on blockchain
   └─> When status = Completed, reads IPFS CID from blockchain
   └─> Downloads result from IPFS
   └─> Saves to local file
   └─> Returns to user

RESULT: User gets image, no centralized server touched!
```

**Key Points**:
- ✅ User's computer → Blockchain (direct)
- ✅ No centralized API server
- ✅ No account creation or login
- ✅ Wallet managed locally
- ✅ Job matched on-chain automatically
- ✅ Results stored on IPFS (decentralized)

### Flow 2: Cached Model (Subsequent Jobs - Much Faster)

```
1. USER (LOCAL COMPUTER)
   └─> Same code as Flow 1:
       result = api.generate_image("runwayml/stable-diffusion-v1-5", "a cat")

2. SDK (LOCAL) - CHECKS MODEL REGISTRY
   └─> Connects to Solana blockchain
   └─> Model found in on-chain registry
   └─> Gets IPFS CID (no coordinator needed!)

3. SDK (LOCAL) - SUBMITS JOB DIRECTLY TO BLOCKCHAIN
   └─> Creates escrow transaction (local wallet)
   └─> Uploads input to IPFS
   └─> Submits job to blockchain
   └─> Job status: Posted

4. SOLANA PROGRAM (ON-CHAIN) - FAST MATCHING
   └─> Finds provider with model ALREADY CACHED
   └─> Instant assignment (provider has it in GPU memory!)
   └─> Job status: Matched → InProgress

5. PROVIDER (DECENTRALIZED GPU NODE) - INSTANT EXECUTION
   └─> Model already loaded in GPU (0ms load time!)
   └─> Downloads input from IPFS
   └─> Runs inference (30-60 seconds)
   └─> Uploads result to IPFS
   └─> Updates blockchain: Completed
   └─> Gets paid automatically

6. SDK (LOCAL) - RETRIEVES RESULT
   └─> Downloads from IPFS
   └─> Returns to user

RESULT: Much faster! No coordinator, no model download, pure peer-to-peer
Time: ~30-60 seconds (vs 5-10 minutes first time)
```

### Flow 3: Using CLI Instead of SDK

```
1. USER (TERMINAL)
   └─> Installs CLI: cargo install inference-cli
   └─> Initializes: inference-cli init (creates local wallet)
   └─> Runs command:
       inference-cli generate \
         --model runwayml/stable-diffusion-v1-5 \
         --prompt "a sunset" \
         --output sunset.png

2. CLI (LOCAL) - SAME AS SDK
   └─> CLI is just a wrapper around SDK functionality
   └─> Connects to Solana blockchain
   └─> Submits job using local wallet
   └─> Polls for completion
   └─> Downloads result from IPFS
   └─> Saves to specified output file

3-6. [Same as Flow 1 or 2]

RESULT: Same as SDK, just via command-line
```

### Flow 4: Provider Running Node

```
1. PROVIDER (TERMINAL)
   └─> Installs CLI: cargo install inference-cli
   └─> Starts node:
       inference-cli provider start --gpu A100 --min-price 0.01

2. PROVIDER NODE - REGISTERS ON BLOCKCHAIN
   └─> Creates provider account on Solana
   └─> Registers GPU capabilities (A100, 40GB)
   └─> Lists cached models
   └─> Sets pricing
   └─> Status: ACTIVE (visible on-chain to everyone)

3. PROVIDER NODE - MONITORS BLOCKCHAIN
   └─> Watches for job assignments
   └─> When assigned, executes automatically
   └─> Updates status on blockchain
   └─> Receives payment automatically

4. EARNINGS
   └─> Provider can check: inference-cli provider earnings
   └─> All earnings visible on blockchain
   └─> Paid in SOL directly to provider's wallet

RESULT: Provider earns SOL by processing jobs, fully decentralized
```

---

## Component Interactions (Decentralized)

### SDK/CLI (Local) ↔ Solana Blockchain (Public)
- **Job submission**: SDK creates transaction, submits to blockchain
- **Status polling**: SDK queries blockchain for job status
- **Provider discovery**: SDK reads provider registry from blockchain
- **Model lookup**: SDK queries model registry from blockchain
- **Payment**: SDK creates escrow transaction on blockchain
- **All interactions are direct** - no centralized API

### Solana Program (On-Chain) ↔ Provider Nodes (Decentralized)
- **Provider registration**: Providers register on-chain (public)
- **Job matching**: Solana program assigns jobs (on-chain logic)
- **Status updates**: Providers update job status on-chain
- **Payment release**: Automatic when job marked complete
- **All coordination on-chain** - no central server

### Provider Nodes ↔ IPFS (Decentralized Storage)
- **Model download**: Providers fetch models from IPFS
- **Input download**: Providers fetch job inputs from IPFS
- **Result upload**: Providers upload results to IPFS
- **Decentralized storage** - no central file server

### Coordinator (Helper) ↔ IPFS
- **Only used for NEW models** not yet on IPFS
- Coordinator fetches from HuggingFace/CivitAI
- Uploads to IPFS
- Registers on blockchain
- **Could be run by anyone** - decentralized service

### What's NOT in the Flow
❌ **No centralized webapp** - users don't go to a website  
❌ **No centralized API** - SDK talks to blockchain directly  
❌ **No user database** - wallets are local, blockchain is registry  
❌ **No authentication server** - blockchain validates transactions  
❌ **No central job queue** - job queue is on-chain (public)

---

## Data Flow

### Model Flow
```
HuggingFace/CivitAI
    ↓ (Coordinator downloads)
IPFS (pinned on Pinata)
    ↓ (Provider downloads)
Provider GPU Memory (cached)
    ↓ (Inference execution)
Result
```

### Job Flow
```
Developer Code
    ↓ (SDK submits)
Solana Program (job created)
    ↓ (matching)
Provider Node or Cloud Run
    ↓ (execution)
IPFS (result stored)
    ↓ (SDK retrieves)
Developer Result
```

### Payment Flow
```
Developer Wallet
    ↓ (escrow created)
Solana Program (payment held)
    ↓ (job completes)
Provider Wallet (payment released)
```

---

## Current State (v1.2 Planning)

### What Exists
- ✅ Architecture documentation (comprehensive)
- ✅ Task documentation (simplified)
- ✅ Integration guides
- ✅ Roadmap and planning

### What's Being Built
- 🔄 Solana Program (on-chain orchestration)
- 🔄 Coordinator Service (model resolution)
- 🔄 Provider Nodes (GPU execution)
- 🔄 Client SDK (Modal-compatible API)
- 🔄 Cloud Run Integration (serverless containers)

### Target Features (v1.2)
- Basic `@app.function()` decorator
- HuggingFace/CivitAI model import
- Basic inference execution
- Solana job matching
- Payment escrow
- IPFS storage
- Basic Python SDK

---

## Simplified Task Model's Role

The **simplified task model** (see `docs/tasks/`) helps developers understand how to:

1. **Get Started** (`MINIMAL_PATH.md`)
   - Install SDK
   - Run first inference
   - Deploy provider node
   - Deploy Cloud Run service

2. **Build Functions** (`02-build/`)
   - Create inference functions
   - Import models
   - Build workflows

3. **Deploy Services** (`03-deploy/`)
   - Deploy to Cloud Run
   - Deploy containerized services
   - Run inference jobs

4. **Integrate Services** (`04-integrate/`)
   - Integrate ComfyUI
   - Integrate AIDreamBees
   - Setup Solana-Cloud Run integration

5. **Manage & Monitor** (`05-manage/`)
   - Manage costs
   - Monitor services
   - Maintain services

**The simplified model reduces complexity** by:
- Providing minimal viable paths
- Grouping related steps
- Moving advanced features to optional sections
- Reducing checkboxes to major milestones only

---

## Key Concepts

### Model Caching Strategy
- **GPU Memory**: Fastest (0ms), limited capacity
- **SSD Cache**: Fast (50-200ms), larger capacity
- **IPFS**: Slowest (1-10s), unlimited capacity
- **Strategy**: Cache in GPU → SSD → IPFS (hierarchical)

### Job Matching Algorithm
1. Find providers with matching GPU specs
2. Prefer providers with model already cached
3. Consider provider reputation
4. Consider price (if multiple options)
5. Assign job to best match

### Payment System
- **Escrow**: Payment held on-chain until job completes
- **Automatic Release**: Payment released when job status = Completed
- **Refund**: Payment refunded if job fails or times out
- **Transparent**: All payments visible on-chain

### Service Integration
- **Cloud Run**: Serverless containers (ComfyUI, AIDreamBees)
- **Adapter Pattern**: Bridge between Solana and Cloud Run
- **Event-Driven**: Cloud Run services listen to Solana events
- **Dynamic CORS**: Handles on-demand Cloud Run deployments

---

## Technology Stack

### Blockchain
- **Solana**: On-chain orchestration
- **Anchor Framework**: Solana program development
- **Rust**: Solana program language

### Storage
- **IPFS**: Decentralized storage
- **Pinata**: IPFS pinning service

### Compute
- **Provider Nodes**: GPU compute (Rust)
- **Cloud Run**: Serverless containers (Python/Docker)

### Services
- **Coordinator**: Model resolution (Node.js)
- **ComfyUI**: Workflow execution (Python)
- **AIDreamBees**: API server (Django/Python)

### Client
- **Python SDK**: Modal-compatible API
- **TypeScript SDK**: Browser/Node.js support
- **Web UI**: Next.js dashboard

---

## Development Workflow (Decentralized)

### For Users (Generate Images via SDK)
```bash
# 1. Install
pip install inference-api

# 2. Use (that's it!)
python << EOF
from inference_api import ModelAPI
result = ModelAPI().generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a sunset'
)
result.save('sunset.png')
EOF
```

**What happened**:
- ✅ Local wallet created automatically
- ✅ Job submitted to Solana blockchain
- ✅ Matched to provider on-chain
- ✅ Result downloaded from IPFS
- ✅ No account creation, no webapp, no intermediary

### For Users (Generate Images via CLI)
```bash
# 1. Install
cargo install inference-cli

# 2. Initialize (creates local wallet)
inference-cli init

# 3. Generate
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a sunset" \
  --output sunset.png

# 4. Check status
inference-cli jobs list

# 5. Optional: Start local dashboard
inference-cli dashboard  # Opens localhost:8080
```

### For Providers (Earn SOL with GPU)
```bash
# 1. Install
cargo install inference-cli

# 2. Start provider node
inference-cli provider start \
  --gpu A100 \
  --wallet ~/.inference_api/provider_wallet.json \
  --min-price 0.01

# Provider automatically:
# - Registers on Solana blockchain
# - Accepts job assignments
# - Processes jobs
# - Receives payments
```

### For Infrastructure Operators (Deploy Core Services)
```bash
# Deploy Solana program (on-chain orchestration)
cd programs/gpu-cluster
anchor build
anchor deploy

# Deploy coordinator (model resolution)
cd coordinator
cargo run --release

# Both services are helpers, not required for user-provider interaction
```

---

## File Structure Overview

```
decentralized_compute_cluster/
├── programs/gpu-cluster/     # Solana program (on-chain)
├── coordinator/              # Model resolution service
├── provider-node/            # GPU compute nodes
├── client-sdk/               # Python/TypeScript SDK
├── web-ui/                   # Dashboard
└── docs/                     # Documentation
    ├── PROJECT_FLOW.md       # This file
    ├── tasks/                # Simplified task guides
    ├── architecture/         # System architecture
    ├── integration/          # Integration guides
    └── roadmap/              # Planning docs
```

---

## Summary

**The decentralized project flow is:**
1. User installs SDK or CLI locally
2. SDK/CLI connects directly to Solana blockchain
3. Job submitted on-chain with escrowed payment
4. Solana program matches job to provider (on-chain, automatic)
5. Provider executes and uploads result to IPFS
6. SDK/CLI downloads result from IPFS
7. Payment released automatically on-chain

**Key Innovation**: 
- **Truly decentralized** - no centralized webapp or API
- **Zero-setup** - wallet created automatically
- **Peer-to-peer** - jobs matched on-chain
- **Privacy-preserving** - no central user database

**Key Advantages**: 
- ✅ 90% cheaper than Modal
- ✅ Fully decentralized, no single point of failure
- ✅ Transparent on-chain
- ✅ Censorship-resistant
- ✅ Privacy-preserving
- ✅ Self-sovereign operation

**Architecture Philosophy**:
- **No centralized webapp** - Users run local SDK/CLI
- **No central API** - Direct blockchain interaction
- **No user database** - Wallets managed locally
- **No intermediary** - Peer-to-peer matching on-chain

**Current Status**: Building SDK and CLI as primary interfaces.

---

**Last Updated**: December 4, 2025  
**Status**: ✅ Decentralized architecture documented  
**Strategy**: SDK & CLI First (see [SDK_CLI_STRATEGY.md](./SDK_CLI_STRATEGY.md))

