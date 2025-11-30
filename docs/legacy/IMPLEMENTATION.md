# Implementation Guide

> **Note**: For architecture overview, see [ARCHITECTURE.md](./ARCHITECTURE.md)

This document provides step-by-step implementation guidance for building the on-chain inference platform.

## Table of Contents

1. [Storage Implementation](#storage-implementation)
2. [Solana Program](#solana-program)
3. [Coordinator Service](#coordinator-service)
4. [Provider Node](#provider-node)
5. [Client SDK](#client-sdk)

---

## Storage Implementation

### Setup IPFS Infrastructure

**1. Get API Keys:**
- Infura IPFS: https://infura.io (Project ID + Secret)
- Pinata: https://pinata.cloud (JWT token)

**2. Install Dependencies:**
```bash
cd coordinator
npm install ipfs-http-client @pinata/sdk
```

**3. Environment Variables:**
```bash
IPFS_URL=https://ipfs.infura.io:5001/api/v0
IPFS_PROJECT_ID=your_project_id
IPFS_PROJECT_SECRET=your_project_secret
PINATA_JWT=your_pinata_jwt
IPFS_GATEWAY=https://ipfs.io/ipfs/
```

### Model Storage Service

```typescript
// coordinator/src/model-storage.ts

import { create } from 'ipfs-http-client';
import pinataSDK from '@pinata/sdk';

export class ModelStorage {
  private ipfs: any;
  private pinata: any;

  constructor() {
    this.ipfs = create({
      url: process.env.IPFS_URL,
      headers: {
        authorization: `Basic ${Buffer.from(
          `${process.env.IPFS_PROJECT_ID}:${process.env.IPFS_PROJECT_SECRET}`
        ).toString('base64')}`
      }
    });

    if (process.env.PINATA_JWT) {
      this.pinata = pinataSDK({ pinataJWT: process.env.PINATA_JWT });
    }
  }

  async uploadModel(modelFile: Buffer): Promise<string> {
    const result = await this.ipfs.add(modelFile, {
      pin: false,
      cidVersion: 1,
      hashAlg: 'sha2-256',
    });

    const cid = result.cid.toString();

    // Pin for persistence
    if (this.pinata) {
      await this.pinata.pinByHash(cid);
    } else {
      await this.ipfs.pin.add(cid);
    }

    return cid;
  }

  async uploadData(data: Buffer): Promise<string> {
    // Temporary storage (not pinned)
    const result = await this.ipfs.add(data, {
      pin: false,
      cidVersion: 1,
    });
    return result.cid.toString();
  }

  async getData(cid: string): Promise<Buffer> {
    const chunks: Uint8Array[] = [];
    for await (const chunk of this.ipfs.cat(cid)) {
      chunks.push(chunk);
    }
    return Buffer.concat(chunks);
  }
}
```

### API Endpoints

```typescript
// coordinator/src/index.ts

import { ModelStorage } from './model-storage';
import multer from 'multer';

const upload = multer({ storage: multer.memoryStorage() });
const modelStorage = new ModelStorage();

// Model upload (pinned)
app.post('/api/models/upload', upload.single('model'), async (req, res) => {
  const cid = await modelStorage.uploadModel(req.file.buffer);
  res.json({ cid });
});

// Data upload (temporary)
app.post('/api/data/upload', upload.single('data'), async (req, res) => {
  const cid = await modelStorage.uploadData(req.file.buffer);
  res.json({ cid });
});

// Data retrieval
app.get('/api/data/:cid', async (req, res) => {
  const data = await modelStorage.getData(req.params.cid);
  res.setHeader('Content-Type', 'application/octet-stream');
  res.send(data);
});
```

---

## Solana Program

### Model Account

```rust
// programs/gpu-cluster/src/state/model.rs

use anchor_lang::prelude::*;

#[account]
pub struct ModelAccount {
    pub owner: Pubkey,
    pub name: String,               // Max 100 chars
    pub ipfs_cid: String,           // Max 100 chars
    pub framework: String,          // Max 50 chars
    pub size_bytes: u64,
    pub created_at: i64,
}

impl ModelAccount {
    pub const MAX_SIZE: usize = 8 + 32 + 4 + 100 + 4 + 100 + 4 + 50 + 8 + 8;
}
```

### Inference Job Account

```rust
// programs/gpu-cluster/src/state/inference_job.rs

#[account]
pub struct InferenceJob {
    pub client: Pubkey,
    pub model_cid: String,           // Reference to model
    pub input_cid: String,          // Input data on IPFS
    pub output_cid: Option<String>,  // Result (set after completion)
    pub provider: Option<Pubkey>,
    pub status: JobStatus,
    pub payment: u64,                // Payment in lamports
    pub created_at: i64,
    pub completed_at: Option<i64>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq)]
pub enum JobStatus {
    Posted,
    Matched,
    InProgress,
    Completed,
    Failed,
}
```

### Instructions

```rust
// programs/gpu-cluster/src/instructions/submit_inference.rs

pub fn handler(
    ctx: Context<SubmitInference>,
    model_cid: String,
    input_cid: String,
) -> Result<()> {
    let job = &mut ctx.accounts.job;
    let clock = Clock::get()?;

    job.client = ctx.accounts.client.key();
    job.model_cid = model_cid;
    job.input_cid = input_cid;
    job.status = JobStatus::Posted;
    job.created_at = clock.unix_timestamp;
    job.completed_at = None;

    Ok(())
}

// programs/gpu-cluster/src/instructions/complete_inference.rs

pub fn handler(
    ctx: Context<CompleteInference>,
    output_cid: String,
) -> Result<()> {
    let job = &mut ctx.accounts.job;
    let clock = Clock::get()?;

    require!(job.provider == Some(ctx.accounts.provider.key()), ErrorCode::Unauthorized);
    require!(job.status == JobStatus::InProgress, ErrorCode::InvalidState);

    job.output_cid = Some(output_cid);
    job.status = JobStatus::Completed;
    job.completed_at = Some(clock.unix_timestamp);

    // Release payment from escrow
    // ... escrow release logic ...

    Ok(())
}
```

---

## Provider Node

### Model Cache

```rust
// provider-node/src/model_cache.rs

use std::collections::HashMap;
use std::path::PathBuf;

pub struct CachedModel {
    pub path: PathBuf,
    pub loaded: bool, // Whether loaded into GPU memory
}

pub struct ModelCache {
    cache: HashMap<String, CachedModel>,
    cache_dir: PathBuf,
}

impl ModelCache {
    pub async fn ensure_loaded(&mut self, model_cid: &str) -> Result<()> {
        if !self.cache.contains_key(model_cid) {
            // Download from IPFS
            let model_data = self.download_from_ipfs(model_cid).await?;
            
            // Save to cache
            let path = self.cache_dir.join(model_cid);
            fs::write(&path, model_data)?;
            
            // Load into GPU
            let model = self.load_to_gpu(&path).await?;
            
            self.cache.insert(model_cid.to_string(), CachedModel {
                path,
                loaded: true,
            });
        }
        Ok(())
    }

    async fn download_from_ipfs(&self, cid: &str) -> Result<Vec<u8>> {
        let url = format!("https://ipfs.io/ipfs/{}", cid);
        let response = reqwest::get(&url).await?;
        Ok(response.bytes().await?.to_vec())
    }

    async fn load_to_gpu(&self, path: &PathBuf) -> Result<LoadedModel> {
        // Load model into GPU memory
        // Implementation depends on framework (PyTorch, TensorFlow, etc.)
        Ok(LoadedModel::new(path)?)
    }
}
```

### Inference Runner

```rust
// provider-node/src/inference_runner.rs

pub struct InferenceRunner {
    model_cache: ModelCache,
}

impl InferenceRunner {
    pub async fn run_inference(
        &mut self,
        model_cid: &str,
        input_data: Vec<u8>
    ) -> Result<Vec<u8>> {
        // Ensure model is loaded (cached if already loaded)
        self.model_cache.ensure_loaded(model_cid).await?;
        
        // Get cached model
        let model = self.model_cache.get(model_cid)?;
        
        // Run inference
        let output = model.infer(input_data).await?;
        
        Ok(output)
    }
}
```

### Job Processor

```rust
// provider-node/src/job_processor.rs

pub struct JobProcessor {
    runner: InferenceRunner,
    solana_client: SolanaClient,
}

impl JobProcessor {
    pub async fn process_job(&mut self, job: InferenceJob) -> Result<()> {
        // 1. Download input data
        let input = download_from_ipfs(&job.input_cid).await?;
        
        // 2. Run inference
        let output = self.runner.run_inference(&job.model_cid, input).await?;
        
        // 3. Upload result
        let output_cid = upload_to_ipfs(output).await?;
        
        // 4. Complete job on-chain
        self.solana_client
            .complete_inference_job(job.id, output_cid)
            .await?;
        
        Ok(())
    }
}
```

---

## Client SDK

### Inference Client

```rust
// client-sdk/src/inference_client.rs

pub struct InferenceClient {
    program: Program,
    coordinator: CoordinatorClient,
}

impl InferenceClient {
    pub async fn submit_inference(
        &self,
        model_cid: &str,
        input_data: Vec<u8>
    ) -> Result<InferenceJob> {
        // 1. Upload input to coordinator
        let input_cid = self.coordinator.upload_data(input_data).await?;
        
        // 2. Submit job on-chain
        let job = self.program
            .request()
            .accounts(SubmitInference {
                client: self.wallet.pubkey(),
                job: job_pubkey,
                // ...
            })
            .args(SubmitInferenceArgs {
                model_cid: model_cid.to_string(),
                input_cid,
            })
            .send()
            .await?;
        
        Ok(job)
    }

    pub async fn get_result(&self, job_pubkey: Pubkey) -> Result<Vec<u8>> {
        // 1. Fetch job from chain
        let job = self.program.account::<InferenceJob>(job_pubkey).await?;
        
        // 2. Check if completed
        if job.status != JobStatus::Completed {
            return Err(Error::JobNotCompleted);
        }
        
        // 3. Download result
        let result = self.coordinator.get_data(&job.output_cid.unwrap()).await?;
        
        Ok(result)
    }
}
```

---

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_model_cache() {
        let mut cache = ModelCache::new("/tmp/models").await.unwrap();
        cache.ensure_loaded("QmTest123").await.unwrap();
        assert!(cache.cache.contains_key("QmTest123"));
    }
}
```

### Integration Tests

```typescript
describe('Model Storage', () => {
  it('should upload and retrieve model', async () => {
    const model = Buffer.from('test model');
    const cid = await modelStorage.uploadModel(model);
    const retrieved = await modelStorage.getData(cid);
    expect(retrieved).toEqual(model);
  });
});
```

---

## Deployment

### Coordinator

```bash
# Build
cd coordinator
npm run build

# Run
npm start

# Or with PM2
pm2 start dist/index.js --name coordinator
```

### Provider Node

```bash
# Build
cd provider-node
cargo build --release

# Run
./target/release/provider-node start

# Or as service
systemctl start provider-node
```

---

*Last Updated: 2025-01-28*
*Implementation Guide*

