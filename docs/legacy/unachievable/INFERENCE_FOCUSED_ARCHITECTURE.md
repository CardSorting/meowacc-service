# Implementation Guide - Inference Platform

> **Note**: This document has been moved to [IMPLEMENTATION.md](./IMPLEMENTATION.md). This file is kept for reference but may be outdated.

For the latest implementation guide, see [IMPLEMENTATION.md](./IMPLEMENTATION.md).
For architecture overview, see [ARCHITECTURE.md](./ARCHITECTURE.md).

---

## Simplified Architecture

### Modal's Approach (Reference)
```
Client → API Request → Modal Platform → Load Model → Run Inference → Return Result
         (with input)                    (cached)      (GPU)          (JSON)
```

### Our On-Chain Approach
```
Client → Submit Job (on-chain) → Solana Program → Match Provider → Provider Runs Inference → Return Result (on-chain)
         (input data)              (orchestration)   (model cached)   (GPU)                    (IPFS + on-chain)
```

---

## Key Simplifications

### 1. Storage: Just Enough for Inference

**What We Need:**
- Store model files (one-time upload)
- Store input data (per inference request)
- Store output results (per inference request)

**Simplified Approach:**
- **Models**: IPFS (pinned once, providers cache locally)
- **Input/Output**: IPFS (temporary, can be garbage collected)
- **Metadata**: Solana (model registry, job state)

**No Need For:**
- Complex versioning systems
- Model marketplaces
- Long-term archival
- Delta updates

### 2. Focus: Inference Only

**What We Do:**
- ✅ Model serving (providers load models once)
- ✅ Inference execution (providers run inference on input)
- ✅ Result delivery (return outputs)
- ✅ Payment per inference (pay-per-use)

**What We Don't Do:**
- ❌ Model training
- ❌ Fine-tuning
- ❌ Complex model management
- ❌ Multi-stage pipelines

### 3. Provider Model: Like Vast.ai but On-Chain

**Vast.ai Model:**
- Providers rent out GPUs
- Clients get GPU access
- Clients run their own code

**Our Model:**
- Providers register GPUs on-chain
- Providers pre-load models (cache locally)
- Clients submit inference requests
- Providers execute inference, return results
- Payment handled on-chain

---

## Core Components

### 1. Model Storage (Simplified)

**Storage Flow:**
```
1. Client uploads model → IPFS → Get CID
2. Register model on Solana (CID, metadata)
3. Provider downloads model once → Caches locally
4. Provider uses cached model for all inference requests
```

**Implementation:**
```typescript
// coordinator/src/model-storage.ts

export class ModelStorage {
  // Upload model (one-time)
  async uploadModel(modelFile: Buffer): Promise<string> {
    const cid = await ipfs.add(modelFile);
    await pinata.pinByHash(cid); // Pin for persistence
    return cid;
  }
  
  // That's it - simple!
}
```

**Cost:**
- Upload: $0.00025 (Solana transaction)
- Storage: $0.10/month per 500MB (Pinata)
- Downloads: FREE (providers download once, cache forever)

---

### 2. Inference Job Flow

**Job Lifecycle:**
```
1. Client submits inference request (on-chain)
   - Input data → IPFS → CID
   - Model CID (reference to pre-registered model)
   - Payment escrow
   
2. Solana program matches job to provider
   - Provider has model cached locally
   - Provider is available
   - Price matches
   
3. Provider executes inference
   - Loads model from cache (already loaded)
   - Runs inference on input data
   - Returns result
   
4. Result stored and payment released
   - Result → IPFS → CID
   - CID stored on-chain
   - Payment released from escrow
```

**On-Chain Job Structure:**
```rust
// programs/gpu-cluster/src/state/inference_job.rs

#[account]
pub struct InferenceJob {
    pub client: Pubkey,
    pub model_cid: String,        // Pre-registered model
    pub input_cid: String,        // Input data on IPFS
    pub output_cid: Option<String>, // Result (set after completion)
    pub provider: Option<Pubkey>,  // Assigned provider
    pub status: JobStatus,
    pub payment: u64,              // Payment in SOL
    pub created_at: i64,
    pub completed_at: Option<i64>,
}

pub enum JobStatus {
    Posted,
    Matched,
    InProgress,
    Completed,
    Failed,
}
```

---

### 3. Provider Model Caching

**Provider Workflow:**
```rust
// provider-node/src/inference_runner.rs

pub struct InferenceRunner {
    cached_models: HashMap<String, LoadedModel>, // CID -> Model
}

impl InferenceRunner {
    // Load model once, cache forever
    pub async fn ensure_model_loaded(&mut self, model_cid: &str) -> Result<()> {
        if !self.cached_models.contains_key(model_cid) {
            // Download from IPFS (first time only)
            let model_data = download_from_ipfs(model_cid).await?;
            
            // Load into GPU memory
            let model = load_model_to_gpu(model_data).await?;
            
            // Cache it
            self.cached_models.insert(model_cid.to_string(), model);
        }
        Ok(())
    }
    
    // Run inference (model already cached)
    pub async fn run_inference(
        &mut self,
        model_cid: &str,
        input_data: Vec<u8>
    ) -> Result<Vec<u8>> {
        // Model is already loaded and cached
        let model = self.cached_models.get(model_cid).unwrap();
        
        // Run inference
        let output = model.infer(input_data).await?;
        
        Ok(output)
    }
}
```

**Key Insight:** Provider downloads model ONCE, uses it for THOUSANDS of inference requests.

---

## Practical Example: Image Classification

### Client Side

```typescript
// Client wants to classify an image

// 1. Upload input image to IPFS
const imageBuffer = fs.readFileSync('cat.jpg');
const inputCid = await ipfs.add(imageBuffer);

// 2. Submit inference job on-chain
await program.methods
  .submitInferenceJob(
    'QmModelCID123',  // Pre-registered ResNet model
    inputCid,         // Input image
    new BN(0.001 * LAMPORTS_PER_SOL) // Payment
  )
  .accounts({
    client: wallet.publicKey,
    // ... other accounts
  })
  .rpc();

// 3. Wait for result (poll or listen to events)
const job = await program.account.inferenceJob.fetch(jobPubkey);
const resultCid = job.outputCid;

// 4. Download result from IPFS
const result = await ipfs.cat(resultCid);
// Result: { class: 'cat', confidence: 0.95 }
```

### Provider Side

```rust
// Provider receives job assignment

// 1. Check if model is cached (it is - loaded hours ago)
let model_cid = job.model_cid;
runner.ensure_model_loaded(&model_cid).await?; // Fast - already cached

// 2. Download input data
let input_data = download_from_ipfs(&job.input_cid).await?;

// 3. Run inference (model already in GPU memory)
let output = runner.run_inference(&model_cid, input_data).await?;

// 4. Upload result to IPFS
let output_cid = upload_to_ipfs(output).await?;

// 5. Complete job on-chain
program.methods
  .complete_inference_job(output_cid)
  .accounts({
    provider: provider_wallet.public_key(),
    job: job_pubkey,
  })
  .rpc()
  .await?;
```

---

## Cost Model (Inference-Focused)

### Per Inference Request

**Client Pays:**
- Solana transaction: $0.00025 (submit job)
- Solana transaction: $0.00025 (retrieve result)
- Inference payment: $0.01 - $0.10 (depending on model size)
- **Total: ~$0.01 - $0.10 per inference**

**Provider Receives:**
- Inference payment: $0.01 - $0.10
- Minus Solana fees: $0.0005
- **Net: ~$0.01 - $0.10 per inference**

**Platform Costs:**
- Model storage: $0.10/month per 500MB model (amortized across all inferences)
- Input/output storage: FREE (temporary IPFS, garbage collected)
- **Cost per inference: ~$0.0001 (if 1000 inferences/month)**

### Example: 1000 Inferences/Month on 500MB Model

**Client Total Cost:**
- 1000 × $0.01 = $10/month

**Provider Revenue:**
- 1000 × $0.01 = $10/month

**Platform Cost:**
- Model storage: $0.10/month
- **Platform Profit: $9.90/month (if taking 10% commission)**

---

## Comparison: Modal vs Our Approach

### Modal (Centralized)
```
Client → Modal API → Modal Infrastructure → Inference → Result
         (API key)    (their servers)      (their GPUs)  (JSON)
         
Cost: $0.10 - $1.00 per inference
Control: Modal controls everything
```

### Our Approach (Decentralized, On-Chain)
```
Client → Solana → Provider → Inference → Result
         (on-chain) (decentralized) (their GPU) (on-chain)
         
Cost: $0.01 - $0.10 per inference
Control: Decentralized, transparent, on-chain
```

**Key Differences:**
- ✅ **Decentralized**: No single point of failure
- ✅ **Transparent**: All transactions on-chain
- ✅ **Cheaper**: No platform markup (or minimal)
- ✅ **Open**: Anyone can be a provider
- ❌ **Slower**: On-chain transactions add latency
- ❌ **More complex**: Requires blockchain knowledge

---

## Implementation Priorities

### Phase 1: Core Inference (MVP)
1. ✅ Model upload to IPFS
2. ✅ Model registration on Solana
3. ✅ Provider model caching
4. ✅ Inference job submission
5. ✅ Provider inference execution
6. ✅ Result storage and retrieval

### Phase 2: Optimization
1. Batch inference (multiple inputs, one model load)
2. Result caching (same input = cached result)
3. Model pre-warming (load popular models proactively)

### Phase 3: Advanced Features
1. Streaming results (for long-running inference)
2. Model versioning (A/B testing)
3. Quality metrics (accuracy tracking)

---

## Simplified Storage Requirements

### What We Actually Need

**Models (Long-term):**
- Store once: IPFS + Pinata
- Cost: $0.10/month per 500MB
- Access: Providers download once, cache forever

**Input Data (Short-term):**
- Store per request: IPFS (temporary)
- Cost: FREE (garbage collected after 7 days)
- Access: Provider downloads, processes, discards

**Output Results (Short-term):**
- Store per request: IPFS (temporary)
- Cost: FREE (garbage collected after 7 days)
- Access: Client downloads, can cache if needed

**Metadata (On-chain):**
- Model registry: Solana
- Job state: Solana
- Payment: Solana
- Cost: $0.00025 per transaction

### What We DON'T Need

- ❌ Complex versioning systems
- ❌ Model marketplaces
- ❌ Long-term result archival
- ❌ Delta updates
- ❌ Model compression pipelines
- ❌ Multi-region replication

**Keep it simple: Upload model → Cache on provider → Run inference → Return result**

---

## Provider Economics

### Provider Setup Cost
- GPU: Already owned (or rent from Vast.ai)
- Software: Free (open source)
- Registration: $0.00025 (Solana transaction)

### Provider Operating Cost
- Model download: FREE (one-time, cached)
- Inference execution: GPU electricity (~$0.001 per inference)
- Result upload: FREE (IPFS)
- Solana fees: $0.0005 per job

### Provider Revenue
- Per inference: $0.01 - $0.10
- **Profit per inference: $0.0095 - $0.0995**

### Example: Provider with 1 GPU
- GPU can handle: 10 inferences/second
- At 50% utilization: 5 inferences/second
- Per day: 432,000 inferences
- Revenue: $4,320/day (at $0.01/inference)
- Cost: $432/day (electricity)
- **Profit: $3,888/day**

---

## Client Economics

### Client Cost Per Inference
- Job submission: $0.00025 (Solana)
- Inference payment: $0.01 - $0.10
- Result retrieval: $0.00025 (Solana)
- **Total: $0.0105 - $0.1005 per inference**

### Comparison to Modal
- Modal: $0.10 - $1.00 per inference
- Our platform: $0.01 - $0.10 per inference
- **Savings: 90% cheaper**

### Example: Client Running 10,000 Inferences/Month
- Modal cost: $1,000 - $10,000/month
- Our platform: $100 - $1,000/month
- **Savings: $900 - $9,000/month**

---

## Technical Implementation

### Simplified Model Storage

```typescript
// coordinator/src/model-storage.ts

export class ModelStorage {
  // Upload model once
  async uploadModel(modelFile: Buffer): Promise<{ cid: string }> {
    const cid = await ipfs.add(modelFile);
    await pinata.pinByHash(cid); // Pin for persistence
    return { cid };
  }
  
  // Register on Solana
  async registerModel(cid: string, metadata: ModelMetadata): Promise<string> {
    // Register model account on Solana
    const tx = await program.methods
      .registerModel(metadata.name, cid, metadata.framework)
      .rpc();
    return tx;
  }
}
```

### Inference Job Submission

```typescript
// client-sdk/src/inference-client.ts

export class InferenceClient {
  // Submit inference request
  async submitInference(
    modelCid: string,
    inputData: Buffer
  ): Promise<InferenceJob> {
    // 1. Upload input to IPFS
    const inputCid = await ipfs.add(inputData);
    
    // 2. Submit job on-chain
    const job = await program.methods
      .submitInferenceJob(modelCid, inputCid, paymentAmount)
      .rpc();
    
    return job;
  }
  
  // Get result
  async getResult(jobPubkey: PublicKey): Promise<Buffer> {
    const job = await program.account.inferenceJob.fetch(jobPubkey);
    if (!job.outputCid) {
      throw new Error('Job not completed');
    }
    
    // Download result from IPFS
    const result = await ipfs.cat(job.outputCid);
    return result;
  }
}
```

### Provider Inference Runner

```rust
// provider-node/src/inference_runner.rs

pub struct InferenceRunner {
    models: HashMap<String, LoadedModel>,
}

impl InferenceRunner {
    // Load model (called once per model)
    pub async fn load_model(&mut self, model_cid: &str) -> Result<()> {
        if self.models.contains_key(model_cid) {
            return Ok(()); // Already loaded
        }
        
        // Download from IPFS
        let model_data = download_from_ipfs(model_cid).await?;
        
        // Load into GPU
        let model = load_to_gpu(model_data).await?;
        
        // Cache
        self.models.insert(model_cid.to_string(), model);
        Ok(())
    }
    
    // Run inference (model already loaded)
    pub async fn infer(
        &self,
        model_cid: &str,
        input: Vec<u8>
    ) -> Result<Vec<u8>> {
        let model = self.models.get(model_cid)
            .ok_or_else(|| anyhow!("Model not loaded"))?;
        
        // Run inference
        let output = model.run(input).await?;
        Ok(output)
    }
}
```

---

## Key Takeaways

1. **Focus on inference only** - no training, no complex pipelines
2. **Simple storage** - IPFS for models (pinned), temporary IPFS for I/O
3. **Provider caching** - models loaded once, used many times
4. **On-chain orchestration** - matching, payment, state on Solana
5. **Cost-effective** - 90% cheaper than Modal
6. **Decentralized** - no single point of failure
7. **Transparent** - all transactions on-chain

**The goal:** Make inference as simple as Modal, but decentralized and on-chain.

---

*Last Updated: 2025-01-28*
*Focused Inference Architecture*

