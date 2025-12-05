# SDK & CLI Core Strategy

**Date**: December 4, 2025  
**Purpose**: Focused implementation strategy for decentralized SDK/CLI first approach  
**Status**: ✅ Active - Implementation Ready

---

## Executive Summary

**The Goal**: Enable anyone to submit AI inference jobs to a decentralized GPU network using ONLY:
1. A Python SDK (`pip install inference-api`)
2. A CLI tool (`brew install inference-cli`)

**No webapp. No accounts. No centralized servers. Just code.**

---

## Why SDK/CLI Only?

### The Problem with Webapps

```
Traditional (Centralized):
User → Webapp → Database → Coordinator → Blockchain → Provider
      ↑
  Single Point of Failure
  Privacy Risk
  Censorship Risk
```

### Our Solution (Decentralized)

```
Decentralized:
User (SDK/CLI) → Blockchain → Provider → IPFS → User
                    ↑
              Public, Unstoppable
```

**Result**: Truly peer-to-peer, censorship-resistant, privacy-preserving AI inference.

---

## Core Architecture

### The 3 Essential Pieces

```
┌─────────────────────────────────────────────────────────┐
│ 1. USER LAYER (SDK/CLI)                                 │
│    - Local wallet management                            │
│    - Direct blockchain interaction                      │
│    - IPFS integration                                   │
└─────────────────────────────────────────────────────────┘
                         ↓
┌─────────────────────────────────────────────────────────┐
│ 2. BLOCKCHAIN LAYER (Solana Program)                    │
│    - Job registry (on-chain)                            │
│    - Provider registry (on-chain)                       │
│    - Payment escrow (on-chain)                          │
└─────────────────────────────────────────────────────────┘
                         ↓
┌─────────────────────────────────────────────────────────┐
│ 3. PROVIDER LAYER (Decentralized GPU Nodes)             │
│    - Watch blockchain for jobs                          │
│    - Process inference                                  │
│    - Upload results to IPFS                             │
│    - Get paid automatically                             │
└─────────────────────────────────────────────────────────┘
```

---

## MVP Features (Phase 1)

### Python SDK - Core Features ONLY

**File**: `sdk/python/inference_api/`

```python
from inference_api import ModelAPI

# That's it. Everything else is automatic.
api = ModelAPI()  # Creates wallet, connects to blockchain
result = api.generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a sunset'
)
result.save('sunset.png')
```

**Essential Components**:

1. **Wallet Management** (`wallet.py`)
   - Generate keypair
   - Store securely at `~/.inference_api/wallet.json`
   - Load existing wallet
   - Query balance

2. **Blockchain Interaction** (`solana.py`)
   - Connect to Solana RPC
   - Submit job transaction
   - Poll job status
   - Handle payments

3. **IPFS Integration** (`ipfs.py`)
   - Upload job parameters
   - Retrieve results
   - Handle timeouts

4. **Job Management** (`jobs.py`)
   - Create job
   - Submit to blockchain
   - Poll status (pending → matched → running → completed)
   - Download result

**That's it. No more for MVP.**

---

### CLI Tool - Core Commands ONLY

**File**: `cli/src/`

```bash
# Initialize (once)
inference-cli init

# Submit job
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a sunset" \
  --output sunset.png

# Check status
inference-cli jobs list
```

**Essential Commands**:

1. `init` - Create wallet and config
2. `generate` - Submit inference job
3. `jobs list` - List your jobs
4. `jobs status <id>` - Check specific job
5. `wallet balance` - Check balance
6. `wallet address` - Get wallet address

**Provider Commands** (Phase 2):
1. `provider start` - Run provider node
2. `provider stats` - View earnings

**That's it. No more for MVP.**

---

## Implementation Roadmap

### Phase 1: MVP SDK (4 weeks)

**Goal**: Working end-to-end demo with SDK

**Week 1-2: Core SDK**
- [ ] Wallet management (create, load, balance)
- [ ] Solana connection and job submission
- [ ] Job status polling
- [ ] Basic error handling

**Week 3: IPFS Integration**
- [ ] Upload job parameters to IPFS
- [ ] Retrieve results from IPFS
- [ ] Handle timeouts

**Week 4: Testing & Polish**
- [ ] End-to-end test on devnet
- [ ] Documentation
- [ ] Package for PyPI

**Deliverable**: `pip install inference-api` works end-to-end

---

### Phase 2: CLI Tool (2 weeks)

**Goal**: CLI wrapping SDK functionality

**Week 5: Core Commands**
- [ ] `init`, `generate`, `jobs list/status`
- [ ] `wallet balance/address`
- [ ] Configuration management
- [ ] Pretty terminal output

**Week 6: Provider Commands**
- [ ] `provider start`
- [ ] `provider stats`
- [ ] Model caching

**Deliverable**: `brew install inference-cli` works end-to-end

---

### Phase 3: Provider Tools (2 weeks)

**Goal**: Enable GPU providers to join network

**Week 7-8: Provider Node**
- [ ] Watch blockchain for jobs
- [ ] Download models
- [ ] Run inference
- [ ] Upload to IPFS
- [ ] Claim payment
- [ ] Docker packaging

**Deliverable**: Anyone can run `docker run inference/provider`

---

### Phase 4: Polish (2 weeks)

**Goal**: Production-ready

**Week 9-10: Advanced Features**
- [ ] Batch processing
- [ ] Webhooks
- [ ] Better error handling
- [ ] Provider selection logic
- [ ] Local dashboard (optional)

**Deliverable**: Production-ready system

---

## SDK Architecture (Simple)

```
inference-api/
├── __init__.py         # Exports ModelAPI
├── client.py           # ModelAPI class (main interface)
├── wallet.py           # Local wallet management
├── solana.py           # Blockchain interaction
├── ipfs.py             # IPFS interaction  
├── jobs.py             # Job lifecycle
└── exceptions.py       # Error types
```

### Key Classes

```python
# client.py
class ModelAPI:
    def __init__(self, config=None):
        self.wallet = Wallet.load_or_create()
        self.solana = SolanaClient(config)
        self.ipfs = IPFSClient(config)
    
    def generate_image(self, model: str, prompt: str, **kwargs):
        # 1. Upload params to IPFS
        params_cid = self.ipfs.upload(...)
        
        # 2. Submit job to blockchain
        job_id = self.solana.submit_job(
            model=model,
            params_cid=params_cid,
            payment=self.calculate_cost(model)
        )
        
        # 3. Poll for completion
        while not job.is_complete:
            job = self.solana.get_job_status(job_id)
            time.sleep(5)
        
        # 4. Download result from IPFS
        result = self.ipfs.download(job.result_cid)
        return result

# wallet.py
class Wallet:
    @staticmethod
    def load_or_create():
        if os.path.exists(WALLET_PATH):
            return Wallet.load(WALLET_PATH)
        else:
            return Wallet.create(WALLET_PATH)
    
    def sign_transaction(self, tx): ...
    def get_balance(self): ...

# solana.py
class SolanaClient:
    def submit_job(self, model, params_cid, payment):
        # Build and sign transaction
        tx = Transaction().add(
            create_job_instruction(
                model=model,
                params_cid=params_cid,
                payment=payment
            )
        )
        return self.connection.send_transaction(tx, self.wallet)
    
    def get_job_status(self, job_id):
        # Read job account from blockchain
        account = self.connection.get_account_info(job_id)
        return Job.deserialize(account.data)

# ipfs.py
class IPFSClient:
    def upload(self, data: bytes) -> str:
        # Upload to IPFS, return CID
        ...
    
    def download(self, cid: str) -> bytes:
        # Download from IPFS by CID
        ...
```

---

## CLI Architecture (Simple)

```
inference-cli/
├── main.rs             # CLI entry point
├── commands/
│   ├── init.rs         # Initialize wallet/config
│   ├── generate.rs     # Submit jobs
│   ├── jobs.rs         # Job management
│   ├── wallet.rs       # Wallet commands
│   └── provider.rs     # Provider commands
└── lib/
    ├── config.rs       # Config management
    └── sdk.rs          # Wrapper around Python SDK (or native Rust SDK)
```

**Note**: CLI can wrap Python SDK or reimplement in Rust. Python SDK first, Rust SDK later if needed for performance.

---

## User Workflows (Simplified)

### Workflow 1: First-Time User

```bash
# Step 1: Install
pip install inference-api

# Step 2: Use (that's it!)
python << EOF
from inference_api import ModelAPI
result = ModelAPI().generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a sunset'
)
result.save('sunset.png')
EOF

# On first run:
# - Wallet created automatically at ~/.inference_api/wallet.json
# - Job submitted to blockchain
# - Result downloaded from IPFS
# - Image saved
```

**No account creation. No login. No webapp. Just code.**

---

### Workflow 2: Using CLI

```bash
# Step 1: Install
brew install inference-cli

# Step 2: Initialize (once)
inference-cli init

# Step 3: Fund wallet (testnet)
inference-cli wallet airdrop 2

# Step 4: Generate
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a sunset" \
  --output sunset.png
```

---

### Workflow 3: Running Provider

```bash
# Step 1: Install
docker pull inference/provider

# Step 2: Run (that's it!)
docker run -d \
  --gpus all \
  -v ~/.inference_api:/root/.inference_api \
  inference/provider:latest
  
# Provider automatically:
# - Registers on blockchain
# - Watches for jobs
# - Processes jobs
# - Earns SOL
```

---

## Configuration (Simple)

### Default Configuration

Everything has sensible defaults. Configuration is **optional**.

**Default paths**:
- Wallet: `~/.inference_api/wallet.json`
- Config: `~/.inference_api/config.json`
- Output: `~/inference_outputs/`

**Default config.json**:
```json
{
  "network": "devnet",
  "solana_rpc_url": "https://api.devnet.solana.com",
  "ipfs_gateway": "https://ipfs.io"
}
```

Users can override via:
1. Config file
2. Environment variables
3. SDK constructor arguments

```python
# Override via constructor
api = ModelAPI(config={
    'network': 'mainnet',
    'solana_rpc_url': 'https://api.mainnet-beta.solana.com'
})
```

---

## Data Flow (Simplified)

### Submit Job Flow

```
1. User calls api.generate_image(model, prompt)
   ↓
2. SDK uploads {model, prompt} to IPFS → CID_params
   ↓
3. SDK submits transaction to Solana:
   - Instruction: CreateJob
   - Data: model_id, CID_params
   - Payment: 0.01 SOL (escrowed)
   ↓
4. Solana program creates job account:
   {
     id: job_123,
     model: "sd-v1.5",
     params_cid: CID_params,
     status: "pending",
     requester: wallet_abc,
     payment: 0.01 SOL
   }
   ↓
5. Provider watches blockchain, sees job
   ↓
6. Provider submits "match" transaction
   ↓
7. Solana program updates job:
   {
     status: "matched",
     provider: provider_xyz
   }
   ↓
8. Provider downloads params from IPFS (CID_params)
   ↓
9. Provider runs inference
   ↓
10. Provider uploads result to IPFS → CID_result
   ↓
11. Provider submits "complete" transaction with CID_result
   ↓
12. Solana program:
    - Updates job: status="completed", result_cid=CID_result
    - Transfers 0.01 SOL from escrow to provider
   ↓
13. SDK polls, sees job completed
   ↓
14. SDK downloads result from IPFS (CID_result)
   ↓
15. Return result to user
```

**All on-chain. All transparent. No centralized server.**

---

## Security Model

### User Security
- ✅ Wallet stored locally (encrypted)
- ✅ Private key never leaves user's machine
- ✅ Payments escrowed on-chain
- ✅ Results verified by content hash (CID)

### Provider Security
- ✅ Payment guaranteed (escrowed before job starts)
- ✅ Cannot be censored or blocked
- ✅ Reputation tracked on-chain

### System Security
- ✅ No central database to hack
- ✅ No API keys to steal
- ✅ No centralized servers to DDoS
- ✅ Blockchain validates all transactions

---

## Cost Model (Simplified)

### For Users
```
Job Cost = Base Price + (Model Size Factor) + (Priority Factor)

Examples:
- SD v1.5 (standard queue): 0.01 SOL (~$0.30)
- SDXL (standard queue): 0.02 SOL (~$0.60)
- SD v1.5 (priority queue): 0.03 SOL (~$0.90)
```

### For Providers
```
Provider Earnings = Job Cost - Network Fee (5%)

Examples:
- SD v1.5 job: 0.0095 SOL (~$0.29)
- SDXL job: 0.019 SOL (~$0.57)

With A100 GPU:
- ~100 jobs/day
- ~0.95 SOL/day (~$28.50)
- ~28.5 SOL/month (~$855)
```

---

## Testing Strategy

### Phase 1: Local Testing
```bash
# 1. Start local Solana validator
solana-test-validator

# 2. Deploy program
anchor deploy

# 3. Run SDK tests
cd sdk/python
pytest tests/

# 4. Manual test
python examples/test_e2e.py
```

### Phase 2: Devnet Testing
```bash
# 1. Deploy to devnet
anchor deploy --provider.cluster devnet

# 2. SDK points to devnet
export SOLANA_NETWORK=devnet

# 3. Test with CLI
inference-cli init
inference-cli wallet airdrop 2
inference-cli generate --model sd-v1.5 --prompt "test"
```

### Phase 3: Mainnet Beta
- Deploy to mainnet
- Limited provider set
- Test with small amounts
- Monitor closely

---

## Success Metrics

### Technical Metrics
- [ ] SDK can submit job end-to-end
- [ ] CLI can submit job end-to-end
- [ ] Provider can process job and earn SOL
- [ ] Average job completion time < 60s
- [ ] Success rate > 95%

### Decentralization Metrics
- [ ] No centralized webapp required
- [ ] No centralized API required
- [ ] No user database exists
- [ ] All data on-chain or IPFS
- [ ] System works without coordinator (for cached models)

### User Experience Metrics
- [ ] Installation time < 2 minutes
- [ ] Time to first job < 5 minutes
- [ ] No account creation needed
- [ ] Zero configuration for basic use

---

## What We're NOT Building (Important)

### ❌ NOT Building:
1. Centralized webapp for users
2. User authentication system
3. Centralized API server
4. User database
5. Hosted job queue
6. Centralized file storage
7. Admin dashboard for "managing" users

### ✅ Building Instead:
1. Python SDK (local)
2. CLI tool (local)
3. Solana program (decentralized)
4. Provider node software (decentralized)
5. Optional local dashboard (runs on localhost)

**Why**: Centralized components contradict decentralization and create single points of failure.

---

## Decision Framework

When deciding whether to add a feature, ask:

1. **Does it require a centralized server?**
   - YES → Don't build it
   - NO → Consider it

2. **Can it run locally on user's machine?**
   - YES → Build it
   - NO → Reconsider

3. **Does it increase centralization risk?**
   - YES → Don't build it
   - NO → Build it

4. **Is it essential for MVP?**
   - NO → Defer to Phase 2+
   - YES → Build it

---

## Next Actions (Immediate)

### For Developers (This Week)

1. **Set up SDK repository structure**
   ```bash
   mkdir -p sdk/python/inference_api
   touch sdk/python/inference_api/{__init__.py,client.py,wallet.py,solana.py,ipfs.py,jobs.py}
   ```

2. **Implement wallet.py**
   - Generate keypair
   - Save/load from `~/.inference_api/wallet.json`
   - Query balance

3. **Implement basic solana.py**
   - Connect to devnet
   - Submit dummy transaction
   - Read account data

4. **Write tests**
   - Unit tests for wallet
   - Integration test for Solana connection

### For Infrastructure (This Week)

1. **Set up Solana program**
   ```bash
   cd programs/gpu-cluster
   anchor build
   anchor test
   ```

2. **Deploy to devnet**
   ```bash
   anchor deploy --provider.cluster devnet
   ```

3. **Document program interface**
   - CreateJob instruction
   - MatchJob instruction  
   - CompleteJob instruction

---

## FAQ

### Q: Why no webapp?
**A**: Webapps create centralization, single points of failure, and privacy risks. SDK/CLI provides better UX for developers and true decentralization.

### Q: What if users want a GUI?
**A**: They can use the optional local dashboard (runs on localhost, no data sent externally) or integrate the SDK into their own apps.

### Q: How do users discover providers?
**A**: Provider registry is on-chain. SDK queries blockchain for available providers.

### Q: How do we handle model updates?
**A**: Model registry on-chain or IPFS. Coordinator can help resolve model IDs to CIDs, but it's just a helper (not required).

### Q: What about rate limiting?
**A**: No rate limiting needed - spam is prevented by transaction fees (must pay SOL for each job).

### Q: How do we prevent abuse?
**A**: Economics prevent abuse (every job costs money). Reputation system can be added on-chain later.

---

## Comparison to Alternatives

### vs Modal
| Feature | Modal | Our Platform |
|---------|-------|--------------|
| **Deployment** | Centralized | Decentralized |
| **Privacy** | Limited | Maximum |
| **Censorship** | Possible | Impossible |
| **Cost** | Higher markup | Direct P2P pricing |
| **Access** | Account required | No account needed |

### vs AWS Lambda
| Feature | AWS Lambda | Our Platform |
|---------|------------|--------------|
| **Setup** | Complex | `pip install` |
| **Billing** | Monthly invoice | Per-job SOL |
| **Provider** | AWS only | Anyone with GPU |
| **Lock-in** | High | None |

---

## Conclusion

**The Core Idea**: 
```python
pip install inference-api
```

Then:
```python
from inference_api import ModelAPI
ModelAPI().generate_image(model='...', prompt='...')
```

**That's it.**

No webapp. No accounts. No centralization.  
Just a Python package that talks directly to the blockchain.

**This is the way.**

---

**Status**: ✅ Strategy Complete  
**Next**: Begin implementation (wallet.py → solana.py → jobs.py)  
**Target**: Working MVP in 4 weeks


