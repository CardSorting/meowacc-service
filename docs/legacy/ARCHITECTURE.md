# On-Chain Inference Platform - Architecture

## Overview

A decentralized, on-chain AI inference platform that mirrors Modal's serverless inference model but orchestrated entirely on Solana blockchain. Similar to Vast.ai's GPU marketplace but with blockchain-based coordination and payment.

**Core Value Proposition:**
- **90% cheaper** than Modal ($0.01-0.10 vs $0.10-1.00 per inference)
- **Fully decentralized** - no single point of failure
- **Transparent** - all transactions on-chain
- **Open marketplace** - anyone can be a provider

---

## System Architecture

### High-Level Flow

```
┌─────────┐         ┌──────────────┐         ┌──────────┐         ┌─────────┐
│ Client  │────────│ Solana Chain │────────│ Provider │────────│  IPFS   │
│         │         │              │         │          │         │         │
│ Upload  │         │ Orchestration│         │ Execute  │         │ Storage │
│ Model   │         │ & Payment    │         │ Inference│         │         │
└─────────┘         └──────────────┘         └──────────┘         └─────────┘
```

### Component Overview

1. **Solana Program** - On-chain orchestration (matching, payment, state)
2. **Coordinator** - Lightweight service for IPFS operations
3. **Provider Node** - GPU compute nodes that execute inference
4. **Client SDK** - Library for submitting inference requests
5. **Web UI** - User interface for clients and providers

---

## Core Concepts

### 1. Model Storage (Simplified)

**Storage Strategy:**
- **Models**: IPFS (pinned via Pinata for persistence)
- **Input/Output**: IPFS (temporary, auto-garbage collected)
- **Metadata**: Solana (model registry, job state)

**Flow:**
```
1. Client uploads model → IPFS → Get CID
2. Register model on Solana (CID + metadata)
3. Provider downloads model once → Caches in GPU memory
4. Provider reuses cached model for all inference requests
```

**Cost:**
- Upload: $0.00025 (Solana transaction)
- Storage: $0.10/month per 500MB (Pinata)
- Downloads: FREE (providers download once, cache forever)

### 2. Inference Job Lifecycle

```
Posted → Matched → InProgress → Completed/Failed
  ↓         ↓          ↓            ↓
Client   Solana    Provider    Result on
submits  matches   executes    IPFS + on-chain
```

**State Transitions:**
1. **Posted**: Client submits inference request with input data
2. **Matched**: Solana program matches job to available provider
3. **InProgress**: Provider executes inference (model already cached)
4. **Completed**: Result stored on IPFS, payment released
5. **Failed**: Payment refunded, error logged

### 3. Provider Model Caching

**Key Optimization:**
- Provider downloads model **once** when first needed
- Model stays cached in GPU memory
- Reused for **thousands** of inference requests
- No re-downloading needed

**Economics:**
- Download cost: $0 (one-time, IPFS gateway)
- Storage cost: $0 (provider's own hardware)
- Efficiency: Model loaded once, used many times

---

## Technical Implementation

### Solana Program Structure

```rust
// Core Accounts
#[account]
pub struct ModelAccount {
    pub owner: Pubkey,
    pub name: String,
    pub ipfs_cid: String,      // Model file on IPFS
    pub framework: String,      // PyTorch, TensorFlow, etc.
    pub size_bytes: u64,
    pub created_at: i64,
}

#[account]
pub struct InferenceJob {
    pub client: Pubkey,
    pub model_cid: String,        // Reference to ModelAccount
    pub input_cid: String,         // Input data on IPFS
    pub output_cid: Option<String>, // Result (set after completion)
    pub provider: Option<Pubkey>,
    pub status: JobStatus,
    pub payment: u64,              // Payment in lamports
    pub created_at: i64,
    pub completed_at: Option<i64>,
}

#[account]
pub struct ProviderAccount {
    pub owner: Pubkey,
    pub gpu_specs: GpuSpecs,
    pub cached_models: Vec<String>, // Model CIDs currently cached
    pub available: bool,
    pub price_per_inference: u64,   // Price in lamports
}
```

### Coordinator Service

**Responsibilities:**
- Upload models to IPFS
- Pin models via Pinata
- Store input/output data (temporary)
- Provide IPFS gateway access

**Minimal Implementation:**
```typescript
// coordinator/src/index.ts

// Model upload
app.post('/api/models/upload', upload.single('model'), async (req, res) => {
  const cid = await ipfs.add(req.file.buffer);
  await pinata.pinByHash(cid);
  res.json({ cid });
});

// Temporary data storage (input/output)
app.post('/api/data/upload', upload.single('data'), async (req, res) => {
  const cid = await ipfs.add(req.file.buffer);
  // Not pinned - temporary, will be garbage collected
  res.json({ cid });
});
```

### Provider Node

**Core Functionality:**
```rust
// provider-node/src/inference_runner.rs

pub struct InferenceRunner {
    cached_models: HashMap<String, LoadedModel>, // CID -> GPU-loaded model
}

impl InferenceRunner {
    // Load model once, cache forever
    pub async fn ensure_model_loaded(&mut self, model_cid: &str) {
        if !self.cached_models.contains_key(model_cid) {
            let model_data = download_from_ipfs(model_cid).await?;
            let model = load_to_gpu(model_data).await?;
            self.cached_models.insert(model_cid.to_string(), model);
        }
    }
    
    // Run inference (model already cached)
    pub async fn run_inference(&self, model_cid: &str, input: Vec<u8>) -> Vec<u8> {
        let model = self.cached_models.get(model_cid).unwrap();
        model.infer(input).await
    }
}
```

---

## Cost Model

### Per Inference Request

**Client Pays:**
- Job submission: $0.00025 (Solana transaction)
- Inference payment: $0.01 - $0.10 (depending on model size)
- Result retrieval: $0.00025 (Solana transaction)
- **Total: ~$0.01 - $0.10 per inference**

**Provider Receives:**
- Inference payment: $0.01 - $0.10
- Minus Solana fees: ~$0.0005
- **Net: ~$0.01 - $0.10 per inference**

**Platform Costs:**
- Model storage: $0.10/month per 500MB (amortized)
- Input/output: FREE (temporary IPFS)
- **Cost per inference: ~$0.0001 (if 1000 inferences/month)**

### Example Scenarios

**Scenario 1: 1000 Inferences/Month on 500MB Model**
- Client total: $10/month (1000 × $0.01)
- Provider revenue: $10/month
- Platform cost: $0.10/month (model storage)
- Platform profit: $9.90/month (if 10% commission)

**Scenario 2: Provider with 1 GPU**
- Capacity: 10 inferences/second
- At 50% utilization: 5 inferences/second
- Per day: 432,000 inferences
- Revenue: $4,320/day (at $0.01/inference)
- Cost: $432/day (electricity)
- **Profit: $3,888/day**

### Comparison to Modal

| Metric | Modal | Our Platform |
|--------|-------|--------------|
| Cost per inference | $0.10 - $1.00 | $0.01 - $0.10 |
| Model storage | Included | $0.10/month per 500MB |
| Transparency | Opaque | Fully on-chain |
| Decentralization | Centralized | Fully decentralized |
| Provider access | Closed | Open to anyone |

**Savings: 90% cheaper at scale**

---

## Data Flow Examples

### Example 1: Image Classification

**Client Side:**
```typescript
// 1. Upload input image
const image = fs.readFileSync('cat.jpg');
const inputCid = await coordinator.uploadData(image);

// 2. Submit inference job
const job = await program.methods
  .submitInferenceJob(
    'QmResNetModel123',  // Pre-registered model CID
    inputCid,
    new BN(0.001 * LAMPORTS_PER_SOL)
  )
  .rpc();

// 3. Wait for result
const result = await waitForJobCompletion(job);
const output = await coordinator.getData(result.outputCid);
// Output: { class: 'cat', confidence: 0.95 }
```

**Provider Side:**
```rust
// 1. Receive job assignment (model already cached from previous job)
let model = runner.get_cached_model(&job.model_cid)?;

// 2. Download input
let input = download_from_ipfs(&job.input_cid).await?;

// 3. Run inference (fast - model in GPU memory)
let output = model.infer(input).await?;

// 4. Upload result
let output_cid = upload_to_ipfs(output).await?;

// 5. Complete job on-chain
complete_job(job.id, output_cid).await?;
```

### Example 2: Text Generation (LLM)

**Client Side:**
```typescript
const prompt = "Write a story about a robot";
const inputCid = await coordinator.uploadData(Buffer.from(prompt));

const job = await program.methods
  .submitInferenceJob('QmLlamaModel456', inputCid, payment)
  .rpc();

const result = await waitForJobCompletion(job);
// Output: Generated text story
```

**Provider Side:**
```rust
// Same flow - model already cached, just run inference
let output = cached_llm.generate(input).await?;
```

---

## Storage Strategy

### Models (Long-term)
- **Storage**: IPFS + Pinata pinning
- **Cost**: $0.10/month per 500MB
- **Access**: Providers download once, cache forever
- **Lifetime**: Permanent (as long as pinned)

### Input Data (Short-term)
- **Storage**: IPFS (unpinned, temporary)
- **Cost**: FREE
- **Access**: Provider downloads, processes, discards
- **Lifetime**: ~7 days (garbage collected)

### Output Results (Short-term)
- **Storage**: IPFS (unpinned, temporary)
- **Cost**: FREE
- **Access**: Client downloads, can cache if needed
- **Lifetime**: ~7 days (garbage collected)

### Metadata (On-chain)
- **Storage**: Solana accounts
- **Cost**: $0.00025 per transaction
- **Access**: Public, queryable
- **Lifetime**: Permanent

---

## Provider Economics

### Setup Costs
- GPU: Already owned (or rent from Vast.ai)
- Software: Free (open source)
- Registration: $0.00025 (Solana transaction)

### Operating Costs
- Model download: FREE (one-time, cached)
- Inference execution: GPU electricity (~$0.001 per inference)
- Result upload: FREE (IPFS)
- Solana fees: $0.0005 per job

### Revenue
- Per inference: $0.01 - $0.10
- **Profit per inference: $0.0095 - $0.0995**

### Scale Example
**Provider with 1 GPU (RTX 4090):**
- Can handle: 10-20 inferences/second (depending on model)
- At 50% utilization: 5-10 inferences/second
- Per day: 432,000 - 864,000 inferences
- Revenue: $4,320 - $8,640/day (at $0.01/inference)
- Cost: $432/day (electricity)
- **Profit: $3,888 - $8,208/day**

---

## Implementation Phases

### Phase 1: Core Inference (MVP)
- [ ] Model upload to IPFS
- [ ] Model registration on Solana
- [ ] Provider model caching
- [ ] Inference job submission
- [ ] Provider inference execution
- [ ] Result storage and retrieval
- [ ] Payment escrow and release

### Phase 2: Optimization
- [ ] Batch inference (multiple inputs, one model load)
- [ ] Result caching (same input = cached result)
- [ ] Model pre-warming (load popular models proactively)
- [ ] Multi-gateway IPFS fallback

### Phase 3: Advanced Features
- [ ] Streaming results (for long-running inference)
- [ ] Model versioning (A/B testing)
- [ ] Quality metrics (accuracy tracking)
- [ ] Provider reputation system

---

## Key Design Decisions

### Why IPFS for Models?
- **Content-addressed**: Same model = same CID (automatic deduplication)
- **Decentralized**: No single point of failure
- **Free downloads**: Gateways serve content for free
- **Persistence**: Pinata ensures models stay available

### Why Solana for Orchestration?
- **Fast**: Sub-second finality
- **Cheap**: $0.00025 per transaction
- **Scalable**: High throughput
- **Programmable**: Smart contracts for complex logic

### Why Provider Caching?
- **Efficiency**: Model loaded once, used thousands of times
- **Speed**: No download delay for cached models
- **Cost**: No bandwidth costs for repeated use
- **Economics**: Makes inference profitable for providers

### Why Temporary I/O Storage?
- **Cost**: FREE (unpinned IPFS)
- **Simplicity**: No cleanup needed (auto garbage collected)
- **Sufficient**: Results only needed for short time
- **Optional**: Clients can pin important results

---

## Comparison to Alternatives

### vs Modal
- ✅ 90% cheaper
- ✅ Decentralized (no vendor lock-in)
- ✅ Transparent (all on-chain)
- ❌ Slightly slower (on-chain transactions)

### vs Vast.ai
- ✅ On-chain orchestration (trustless)
- ✅ Automatic payment (escrow)
- ✅ Model caching (more efficient)
- ❌ More complex setup

### vs Traditional Cloud
- ✅ No egress fees
- ✅ Decentralized storage
- ✅ Open marketplace
- ❌ Requires blockchain knowledge

---

## Security Considerations

### Model Integrity
- Content-addressed storage (CID = hash of content)
- Verify CID matches on-chain metadata
- Providers verify model hash before loading

### Payment Security
- Escrow on Solana (trustless)
- Payment released only on completion
- Refund on failure

### Access Control
- Models can be public (anyone can use)
- Or private (encrypted, key management on-chain)
- Job-level access control via smart contracts

---

## Next Steps

1. **Review architecture** - Ensure alignment with goals
2. **Implement Phase 1** - Core inference functionality
3. **Test with real models** - Validate approach
4. **Optimize** - Improve performance and costs
5. **Scale** - Add more providers and clients

---

*Last Updated: 2025-01-28*
*Architecture Document*

