# System Architecture Overview

**Date**: 2025-12-03  
**Purpose**: High-level overview of the entire decentralized compute cluster architecture.

---

## Complete System Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                         USER INTERFACES                              │
│                                                                       │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────────┐  │
│  │ Web UI       │  │ Python SDK   │  │ REST API                 │  │
│  │ (React)      │  │ (pip install)│  │ (curl/fetch)             │  │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────────────────┘  │
│         │                 │                  │                       │
│         └─────────────────┼──────────────────┘                       │
│                           │                                          │
└───────────────────────────┼──────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────────────────┐
│                      PAYMENT LAYER                                   │
│  Multi-layer payment system with blockchain escrow                   │
│                                                                       │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────────┐  │
│  │ Layer 1      │  │ Layer 2      │  │ Layer 3                  │  │
│  │ Onboarding   │  │ Standard     │  │ Core                     │  │
│  │              │  │              │  │                          │  │
│  │ - Fiat/Card  │  │ - API        │  │ - Direct SOL            │  │
│  │ - Coinbase   │  │ - Multi-coin │  │ - Smart Contract        │  │
│  │ - PayPal     │  │ - Custodial  │  │ - Trustless             │  │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────────────────┘  │
│         │                 │                  │                       │
│         └─────────────────┼──────────────────┘                       │
│                           │                                          │
│                           ▼                                          │
│              ┌─────────────────────────────┐                         │
│              │  Solana Smart Contract      │                         │
│              │  Payment Escrow             │                         │
│              │                             │                         │
│              │  - Lock SOL on job submit   │                         │
│              │  - Release on completion    │                         │
│              │  - Refund on failure        │                         │
│              └─────────────┬───────────────┘                         │
│                            │                                         │
└────────────────────────────┼─────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────┐
│                   COORDINATION LAYER                                 │
│  Job queuing, routing, and state management                          │
│                                                                       │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │  Job Queue Management                                        │    │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │    │
│  │  │ Priority     │  │ Standard     │  │ Batch            │  │    │
│  │  │ (Express)    │  │ (Normal)     │  │ (Economy)        │  │    │
│  │  │ 2x cost      │  │ 1x cost      │  │ 0.5x cost        │  │    │
│  │  │ <30s wait    │  │ <2m wait     │  │ Best effort      │  │    │
│  │  └──────┬───────┘  └──────┬───────┘  └──────┬───────────┘  │    │
│  │         └─────────────────┼──────────────────┘              │    │
│  └───────────────────────────┼─────────────────────────────────┘    │
│                              │                                       │
│  ┌───────────────────────────┼─────────────────────────────────┐    │
│  │  Task Router & Matcher    ▼                                 │    │
│  │                                                              │    │
│  │  - Match jobs to providers based on:                        │    │
│  │    • GPU capabilities (type, memory)                        │    │
│  │    • Model cache (avoid cold starts)                        │    │
│  │    • Provider reputation (success rate)                     │    │
│  │    • Current load (capacity)                                │    │
│  │    • Performance history (speed)                            │    │
│  │                                                              │    │
│  │  - Provider Pull Model:                                     │    │
│  │    Providers request jobs they want                         │    │
│  │    (not pushed by coordinator)                              │    │
│  └──────────────────────────┬───────────────────────────────────┘    │
│                             │                                        │
│  ┌──────────────────────────┼───────────────────────────────────┐   │
│  │  State Tracker & Monitor ▼                                   │   │
│  │                                                               │   │
│  │  Job States:                                                 │   │
│  │  Queued → Assigned → Running → Completed/Failed              │   │
│  │                                                               │   │
│  │  Features:                                                    │   │
│  │  - Heartbeat monitoring (detect dead providers)              │   │
│  │  - Timeout detection (reassign stale jobs)                   │   │
│  │  - Automatic retries (up to 3x)                              │   │
│  │  - Result validation (before payment release)                │   │
│  │  - Reputation tracking (slash on failure)                    │   │
│  └───────────────────────────────────────────────────────────────┘   │
│                                                                       │
└───────────────────────────┬───────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────────────────┐
│                    PROVIDER LAYER                                    │
│  Decentralized network of compute providers                          │
│                                                                       │
│  ┌──────────────────┐  ┌──────────────────┐  ┌─────────────────┐   │
│  │ Provider Node 1  │  │ Provider Node 2  │  │ Provider Node N │   │
│  │                  │  │                  │  │                 │   │
│  │ GPU: A100        │  │ GPU: 4090        │  │ GPU: V100       │   │
│  │ Memory: 80GB     │  │ Memory: 24GB     │  │ Memory: 32GB    │   │
│  │ Models:          │  │ Models:          │  │ Models:         │   │
│  │ - SD 1.5 ✓       │  │ - SDXL ✓         │  │ - SD 1.5 ✓      │   │
│  │ - SDXL ✓         │  │ - Flux ✓         │  │ - LLaMA ✓       │   │
│  │                  │  │                  │  │                 │   │
│  │ Status: Online   │  │ Status: Online   │  │ Status: Busy    │   │
│  │ Jobs: 2/4        │  │ Jobs: 1/2        │  │ Jobs: 4/4       │   │
│  │ Reputation: 95   │  │ Reputation: 88   │  │ Reputation: 92  │   │
│  └────────┬─────────┘  └────────┬─────────┘  └────────┬────────┘   │
│           │                     │                      │             │
│           │ Each provider:      │                      │             │
│           │ 1. Polls for jobs   │                      │             │
│           │ 2. Pulls matching   │                      │             │
│           │ 3. Executes locally │                      │             │
│           │ 4. Submits result   │                      │             │
│           │ 5. Receives payment │                      │             │
│           │                     │                      │             │
└───────────┴─────────────────────┴──────────────────────┴─────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────────────────┐
│                   INFRASTRUCTURE LAYER                               │
│                                                                       │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │  Blockchain (Solana)                                         │   │
│  │  - Smart contract escrow                                     │   │
│  │  - Payment processing                                        │   │
│  │  - Provider registration                                     │   │
│  │  - Reputation scores                                         │   │
│  │  - State anchoring                                           │   │
│  └──────────────────────────────────────────────────────────────┘   │
│                                                                       │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │  Cloud Infrastructure (Google Cloud Run)                     │   │
│  │  - API servers                                               │   │
│  │  - Coordination services                                     │   │
│  │  - Web UI hosting                                            │   │
│  │  - Database (PostgreSQL)                                     │   │
│  │  - Object storage (results)                                  │   │
│  └──────────────────────────────────────────────────────────────┘   │
│                                                                       │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │  Provider Infrastructure (Distributed)                       │   │
│  │  - Docker containers                                         │   │
│  │  - GPU access (NVIDIA runtime)                               │   │
│  │  - Model cache (SSD storage)                                 │   │
│  │  - Local compute                                             │   │
│  └──────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Data Flow Example: Image Generation

### Step-by-Step Flow

```
1. USER SUBMITS JOB
   ↓
   User: "Generate image of sunset"
   Model: "stable-diffusion-v1-5"
   Payment: $2.00 (credit card)

2. PAYMENT PROCESSING
   ↓
   Layer 1: Stripe processes $2.00
   Convert: $2.00 → 0.02 SOL
   Escrow: Lock 0.02 SOL in smart contract
   Status: Payment locked ✓

3. JOB QUEUING
   ↓
   Queue: Standard (2 minute SLA)
   Position: 5th in queue
   Estimated wait: 45 seconds

4. PROVIDER MATCHING
   ↓
   Search: Providers with SD 1.5 cached
   Found: 3 providers available
   Best match: Provider #42 (A100, 95 reputation, model cached)
   Status: Job assigned to Provider #42

5. JOB EXECUTION
   ↓
   Provider: Downloads job details
   Load: Model from cache (instant - cached!)
   Execute: Run inference (12 seconds)
   Validate: Check output (512x512 PNG)
   Upload: Result to storage
   Submit: Result hash to coordinator

6. RESULT VALIDATION
   ↓
   Coordinator: Validates result hash
   Coordinator: Checks image format correct
   Coordinator: Verifies execution time reasonable
   Status: Result valid ✓

7. PAYMENT RELEASE
   ↓
   Smart contract: Release 0.019 SOL to Provider #42
   Platform fee: 0.001 SOL to treasury
   Status: Payment released ✓
   Provider reputation: +1 successful job

8. USER RECEIVES RESULT
   ↓
   Notification: "Your image is ready!"
   Download: https://storage/.../sunset-image.png
   Total time: 58 seconds
   Status: Complete ✓
```

### Timeline

```
t=0s    : User submits job + payment
t=2s    : Payment locked in escrow
t=3s    : Job enters standard queue
t=5s    : Job assigned to Provider #42
t=7s    : Provider starts execution
t=19s   : Provider completes, submits result
t=21s   : Result validated by coordinator
t=23s   : Payment released to provider
t=25s   : User receives download link

Total: 25 seconds (well under 2 minute SLA)
```

---

## Key System Properties

### Decentralization

- **No Central Coordinator**: Providers pull jobs (not pushed)
- **Blockchain Escrow**: Trustless payment processing
- **Provider Autonomy**: Providers choose which jobs to execute
- **Open Network**: Anyone can become a provider

### Scalability

- **Off-Chain Coordination**: Fast job matching and routing
- **On-Chain Settlement**: Periodic state anchoring to blockchain
- **Horizontal Scaling**: Add more providers to increase capacity
- **Queue Prioritization**: Handle traffic spikes with priority queues

### Reliability

- **Automatic Retries**: Jobs retry up to 3 times on failure
- **Timeout Detection**: Stale jobs automatically reassigned
- **Payment Protection**: Escrow ensures no payment until completion
- **Reputation System**: Poor providers naturally filtered out

### Security

- **Cryptographic Verification**: All transactions signed
- **Result Validation**: Output validated before payment
- **Escrow Smart Contract**: Audited, immutable payment logic
- **Provider Authentication**: Public key infrastructure

### Economic Incentives

- **Fair Pricing**: Market-driven rates based on supply/demand
- **Reputation Rewards**: High reputation providers get more jobs
- **Queue Premiums**: Priority queue pays 2x, attracting providers
- **Automated Payments**: No manual payment processing

---

## Component Details

### Payment Layer

**See**: [LAYERED_PAYMENT_APPROACH.md](../integration/LAYERED_PAYMENT_APPROACH.md)

Three layers provide flexibility:
- **Layer 1 (Onboarding)**: Fiat, credit cards, easy entry
- **Layer 2 (Standard)**: API, multi-currency, custodial
- **Layer 3 (Core)**: Direct SOL, trustless, lowest fees

All layers converge on Solana smart contract escrow.

### Coordination Layer

**See**: [COORDINATION_LAYER.md](./COORDINATION_LAYER.md)

Three subsystems:
1. **Queue Management**: Priority, Standard, Batch queues
2. **Task Routing**: Provider matching and job assignment
3. **State Tracking**: Heartbeats, timeouts, retries

Provider pull model enables decentralization.

### Integration

**See**: [COORDINATION_PAYMENT_INTEGRATION.md](../integration/COORDINATION_PAYMENT_INTEGRATION.md)

Tight integration between coordination and payment:
- Jobs only queue after payment locked
- Payment only releases after result validated
- Automatic refunds on failure
- Reputation tied to successful payments

---

## System Metrics

### Performance Targets

| Metric | Target | Notes |
|--------|--------|-------|
| **Priority Queue SLA** | <30s | 95th percentile |
| **Standard Queue SLA** | <2m | 95th percentile |
| **Batch Queue SLA** | Best effort | 5-30 minutes |
| **Payment Lock Time** | <5s | User to escrow |
| **Payment Release Time** | <10s | Completion to provider |
| **Job Success Rate** | >95% | First attempt success |
| **Provider Uptime** | >99% | Network availability |

### Economic Metrics

| Metric | Value | Notes |
|--------|-------|-------|
| **Base Job Cost** | $0.50-$5.00 | Depends on model |
| **Priority Multiplier** | 2x | Express queue |
| **Batch Discount** | 0.5x | Economy queue |
| **Platform Fee** | 5% | Goes to infrastructure |
| **Network Fee** | ~$0.00001 | Solana transaction |
| **Provider Share** | 95% | Of user payment |

### Capacity Metrics

| Metric | Example | Scalability |
|--------|---------|-------------|
| **Active Providers** | 100 | Linear scaling |
| **Total Job Slots** | 400 | 4 slots/provider avg |
| **Jobs per Second** | 20-40 | With 100 providers |
| **Queue Capacity** | 10,000 | Before load shedding |

---

## Failure Modes & Recovery

### Provider Failure

**Scenario**: Provider goes offline mid-job

**Detection**: Heartbeat timeout (60s)

**Recovery**:
1. Mark provider offline
2. Reassign job to different provider
3. Slash provider reputation
4. Payment stays in escrow (not released)

### Payment Failure

**Scenario**: Smart contract can't release payment

**Detection**: Transaction failure or timeout

**Recovery**:
1. Retry payment release (up to 3x)
2. Manual intervention if all retries fail
3. Log for investigation
4. Hold in escrow until resolved

### Queue Overload

**Scenario**: More jobs than capacity

**Detection**: Queue depth >95% of capacity

**Recovery**:
1. Stop accepting batch jobs
2. Increase priority job cost (3x)
3. Notify users of delays
4. Auto-scale: request more providers

### Network Partition

**Scenario**: Coordination service unreachable

**Detection**: Health check failures

**Recovery**:
1. Failover to backup coordinator
2. Recover state from blockchain anchor
3. Resume operation
4. Reprocess in-flight jobs

---

## Future Enhancements

### Phase 1 (Current)
- ✅ Basic job queuing
- ✅ Provider pull model
- ✅ SOL escrow payments
- ✅ Three queue types

### Phase 2 (Next 3 months)
- ⏳ Advanced matching algorithm (ML-based)
- ⏳ Model caching optimization
- ⏳ Cross-region provider support
- ⏳ Batch payment processing

### Phase 3 (6 months)
- ⏳ Layer 1 (fiat) payment support
- ⏳ Advanced analytics dashboard
- ⏳ Provider earnings optimization
- ⏳ Multi-chain support (beyond Solana)

### Phase 4 (12 months)
- ⏳ DAO governance
- ⏳ Community-driven feature voting
- ⏳ Provider staking mechanisms
- ⏳ Insurance pools for failed jobs

---

## Documentation Map

### Getting Started
- **[MVP README](./README.md)**: Start here - choose your path
- **[Quick Reference](./QUICK_REFERENCE.md)**: One-command solutions
- **[Users Path](./01-users/README.md)**: Generate images (5 min)
- **[Providers Path](./02-providers/README.md)**: Run GPU node (10 min)
- **[Developers Path](./03-developers/README.md)**: Deploy services (15 min)

### Architecture
- **[System Architecture](./SYSTEM_ARCHITECTURE.md)**: This document
- **[Coordination Layer](./COORDINATION_LAYER.md)**: Task/queue/job architecture
- **[Payment Layer](../integration/LAYERED_PAYMENT_APPROACH.md)**: Payment system design
- **[Integration](../integration/COORDINATION_PAYMENT_INTEGRATION.md)**: How it all works together

### Advanced
- **[Provider Guide](../PROVIDER_GUIDE.md)**: Detailed provider documentation
- **[Project Flow](../PROJECT_FLOW.md)**: How everything works together
- **[Full Tasks](../tasks/)**: Comprehensive task documentation

---

## Summary

The decentralized compute cluster is a **three-layer system**:

1. **Payment Layer**: Flexible payment entry with trustless escrow
2. **Coordination Layer**: Efficient job distribution and state management
3. **Provider Layer**: Decentralized network of GPU compute

These layers work together to provide:
- **Low cost**: ~$0.50-$5 per job (vs $10-20 on centralized platforms)
- **High reliability**: >95% success rate with automatic retries
- **Fast execution**: <2 minute SLA for standard jobs
- **Fair economics**: Providers earn 95% of user payments
- **Full decentralization**: No central authority, trustless execution

The system is **production-ready** for MVP deployment and scales horizontally by adding more providers.

---

**Last Updated**: 2025-12-03  
**Status**: Architecture Complete - Ready for Implementation

