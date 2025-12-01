# Model Caching Solution: Breaking the 1 GPU = 1 Model Constraint

## Problem

**Current bottleneck:** Models cached directly in GPU memory = **1 GPU = 1 Model = 1 User**
- Cannot serve multiple models simultaneously
- Cannot handle long-tail/rare models efficiently
- Wasted GPU resources
- Poor scalability

## Recommended Solution: Hierarchical Cache with Fast Swapping

**Simple, actionable approach that solves 95% of use cases:**
1. **Hierarchical Cache** (GPU → SSD → IPFS) - handles 100+ models
2. **Fast Swapping** (50-200ms) - swap models between GPU and SSD efficiently

**Result:** 
- ✅ 100+ models accessible per GPU (via SSD)
- ✅ 1 model in GPU at a time (full precision, no quantization)
- ✅ 0ms latency for cached models in GPU
- ✅ 50-200ms latency for models in SSD (fast swap)
- ✅ 1-10s latency for cold models (IPFS download)

**Constraint:** No quantization or compression - models must remain in original format

---

## Architecture

```
┌─────────────────────────────────────────────────┐
│           Request                                │
└─────────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────────┐
│      Model Cache Manager                         │
│  - Checks GPU first (0ms)                       │
│  - Falls back to SSD (50-200ms swap)           │
│  - Downloads from IPFS if needed (1-10s)        │
└─────────────────────────────────────────────────┘
                    ↓
        ┌───────────┴───────────┐
        ↓                       ↓
┌───────────────┐      ┌───────────────┐
│ Tier 1: GPU   │      │ Tier 2: SSD   │
│ (Hot Model)   │      │ (Warm Models) │
│               │      │               │
│ 1 model       │      │ 100+ models   │
│ (full size)   │      │ (full size)   │
│ 0ms load      │      │ 50-200ms swap │
└───────────────┘      └───────────────┘
```

---

## Implementation

### Core Cache Manager

```rust
pub struct ModelCacheManager {
    // Tier 1: GPU memory (single model, full precision)
    gpu_cache: GpuMemoryCache,
    
    // Tier 2: NVMe SSD (full models, no compression)
    ssd_cache: SsdCache,
    
    // Tier 3: IPFS (on-demand download)
    ipfs_client: IpfsClient,
    
    // LRU eviction policy
    eviction_policy: LruEvictionPolicy,
    
    // Fast swap buffer (optimized for 50-200ms swaps)
    swap_buffer: SwapBuffer,
}

impl ModelCacheManager {
    /// Load model through cache hierarchy
    pub async fn load_model(&mut self, model_id: &str) -> Result<LoadedModel> {
        // Step 1: Check GPU cache (0ms if cached)
        if let Some(model) = self.gpu_cache.get(model_id).await? {
            // Update access time for LRU
            self.eviction_policy.record_access(model_id);
            return Ok(model);
        }
        
        // Step 2: Check SSD cache (fast swap to GPU)
        if let Some(model) = self.ssd_cache.get(model_id).await? {
            // Swap current GPU model to SSD if needed
            if !self.gpu_cache.is_empty() {
                let current_model_id = self.gpu_cache.current_model_id().await?;
                self.swap_to_ssd(current_model_id).await?;
            }
            
            // Load model from SSD to GPU (50-200ms)
            let gpu_model = self.swap_buffer.load_to_gpu(&model).await?;
            self.gpu_cache.insert(model_id, gpu_model.clone()).await?;
            self.eviction_policy.record_access(model_id);
            return Ok(gpu_model);
        }
        
        // Step 3: Download from IPFS (1-10s)
        let model_data = self.ipfs_client.download(model_id).await?;
        
        // Store in SSD for future use
        self.ssd_cache.insert(model_id, &model_data).await?;
        
        // Swap current GPU model to SSD if needed
        if !self.gpu_cache.is_empty() {
            let current_model_id = self.gpu_cache.current_model_id().await?;
            self.swap_to_ssd(current_model_id).await?;
        }
        
        // Load downloaded model to GPU
        let gpu_model = self.load_to_gpu(&model_data).await?;
        self.gpu_cache.insert(model_id, gpu_model.clone()).await?;
        self.eviction_policy.record_access(model_id);
        Ok(gpu_model)
    }
    
    /// Swap model from GPU to SSD (fast save)
    async fn swap_to_ssd(&mut self, model_id: &str) -> Result<()> {
        if let Some(model) = self.gpu_cache.remove(model_id).await? {
            // Save to swap buffer first (optimized format for fast reload)
            self.swap_buffer.save_optimized(model_id, &model).await?;
            
            // Also save to SSD cache (full model)
            self.ssd_cache.insert(model_id, &model.serialize()?).await?;
        }
        Ok(())
    }
}
```

### GPU Cache (Single Model)

```rust
pub struct GpuMemoryCache {
    current_model: Option<LoadedModel>,
    current_model_id: Option<String>,
    gpu_memory_gb: u32,
}

impl GpuMemoryCache {
    /// Get model from GPU cache
    pub async fn get(&self, model_id: &str) -> Result<Option<LoadedModel>> {
        if self.current_model_id.as_ref() == Some(&model_id.to_string()) {
            return Ok(self.current_model.clone());
        }
        Ok(None)
    }
    
    /// Insert model into GPU (replaces current)
    pub async fn insert(&mut self, model_id: &str, model: LoadedModel) -> Result<()> {
        // Remove current model if exists
        if let Some(old_id) = &self.current_model_id {
            // Model will be saved to SSD by caller before removal
        }
        
        self.current_model = Some(model);
        self.current_model_id = Some(model_id.to_string());
        
        Ok(())
    }
    
    /// Remove model from GPU (returns it for saving)
    pub async fn remove(&mut self, model_id: &str) -> Result<Option<LoadedModel>> {
        if self.current_model_id.as_ref() == Some(&model_id.to_string()) {
            let model = self.current_model.take();
            self.current_model_id = None;
            return Ok(model);
        }
        Ok(None)
    }
    
    /// Check if GPU cache is empty
    pub fn is_empty(&self) -> bool {
        self.current_model.is_none()
    }
    
    /// Get current model ID
    pub async fn current_model_id(&self) -> Result<String> {
        self.current_model_id.clone()
            .ok_or_else(|| anyhow!("No model in GPU cache"))
    }
}
```

### SSD Cache (Fast Storage)

```rust
pub struct SsdCache {
    storage_path: PathBuf,
    cache_index: HashMap<String, CacheEntry>,
}

struct CacheEntry {
    file_path: PathBuf,
    size_bytes: u64,
    last_accessed: SystemTime,
    access_count: u64,
}

impl SsdCache {
    /// Get model from SSD
    pub async fn get(&self, model_id: &str) -> Result<Option<LoadedModel>> {
        if let Some(entry) = self.cache_index.get(model_id) {
            // Load from SSD (50-200ms for typical model)
            let model_data = tokio::fs::read(&entry.file_path).await?;
            let model = LoadedModel::from_safetensors(&model_data)?;
            
            // Update access stats
            self.update_access_stats(model_id).await?;
            
            return Ok(Some(model));
        }
        Ok(None)
    }
    
    /// Insert model into SSD cache
    pub async fn insert(&mut self, model_id: &str, model_data: &[u8]) -> Result<()> {
        let file_path = self.storage_path.join(format!("{}.safetensors", model_id));
        
        // Write to SSD (async for performance)
        tokio::fs::write(&file_path, model_data).await?;
        
        // Update index
        self.cache_index.insert(model_id.to_string(), CacheEntry {
            file_path: file_path.clone(),
            size_bytes: model_data.len() as u64,
            last_accessed: SystemTime::now(),
            access_count: 1,
        });
        
        Ok(())
    }
    
    /// Check if model exists in cache
    pub fn contains(&self, model_id: &str) -> bool {
        self.cache_index.contains_key(model_id)
    }
}
```

### Fast Swap Buffer (Optimized for 50-200ms Swaps)

```rust
pub struct SwapBuffer {
    storage: FastSsdStorage,  // NVMe SSD with high IOPS
    // No compression - models stored in safetensors format for fast loading
}

impl SwapBuffer {
    /// Save model in optimized format for fast reload (no compression)
    pub async fn save_optimized(
        &self,
        model_id: &str,
        model: &LoadedModel,
    ) -> Result<()> {
        // Convert to safetensors (faster loading than pickle, no compression)
        let safetensors = model.to_safetensors()?;
        
        // Save to fast SSD (optimized path)
        self.storage.write_async(model_id, &safetensors).await?;
        
        Ok(())
    }
    
    /// Load model from swap buffer to GPU (optimized path, 50-200ms)
    pub async fn load_to_gpu(&self, model: &LoadedModel) -> Result<LoadedModel> {
        // If model is already in memory (from SSD cache), just load to GPU
        // If not, this would load from swap buffer
        // Safetensors format allows memory-mapped loading for speed
        
        // Load directly to GPU (safetensors can be memory-mapped)
        let gpu_model = LoadedModel::from_safetensors_gpu(&model.to_safetensors()?).await?;
        
        Ok(gpu_model)
    }
}
```

### LRU Eviction Policy

```rust
pub struct LruEvictionPolicy {
    access_times: HashMap<String, SystemTime>,
    access_frequency: HashMap<String, u64>,
}

impl LruEvictionPolicy {
    /// Record model access
    pub fn record_access(&mut self, model_id: &str) {
        self.access_times.insert(model_id.to_string(), SystemTime::now());
        *self.access_frequency.entry(model_id.to_string()).or_insert(0) += 1;
    }
    
    /// Select model to evict (LRU with frequency weighting)
    pub fn select_eviction_candidate(&self, candidates: &[String]) -> Option<String> {
        candidates
            .iter()
            .min_by_key(|id| {
                let age = self.access_times
                    .get(*id)
                    .and_then(|t| SystemTime::now().duration_since(*t).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(u64::MAX);
                
                let frequency = self.access_frequency.get(*id).copied().unwrap_or(1);
                
                // Lower score = higher eviction priority
                // Age divided by frequency (older and less frequent = evict first)
                age / frequency.max(1)
            })
            .cloned()
    }
}
```

---

## Implementation Phases

### Phase 1: Hierarchical Cache (Weeks 1-2) - **START HERE**

**Priority: Critical - Solves 90% of the problem**

1. **Implement SSD Cache**
   - Store models on NVMe SSD in safetensors format
   - Fast lookup (50-200ms load time)
   - Can hold 100+ models
   - No compression - original model format

2. **Implement GPU Cache**
   - Single model in GPU (full precision)
   - Fast swap to SSD when needed
   - 0ms load time when cached

3. **Implement IPFS Fallback**
   - Download from IPFS if not in SSD
   - Store in SSD after download (no compression)
   - 1-10s load time (acceptable for rare models)

4. **Implement Fast Swap Buffer**
   - Optimized safetensors format
   - Memory-mapped loading for speed
   - 50-200ms swap time

**Result:** Can serve 100+ models per GPU (via SSD), 1 model in GPU at a time, fast swapping

---

## Key Implementation Details

### 1. Model Format for SSD

**Use safetensors format (no compression):**
- Faster loading than pickle
- Memory-mappable for fast GPU loading
- Secure (no arbitrary code execution)
- Standard in modern ML
- **No compression** - original model size

```rust
// Save to SSD (no compression)
let safetensors = model.to_safetensors()?;
ssd_cache.write(model_id, &safetensors).await?;

// Load from SSD (memory-mapped for speed)
let safetensors = ssd_cache.read(model_id).await?;
let model = LoadedModel::from_safetensors(&safetensors)?;
```

### 2. Fast Swapping Strategy

**Optimize for 50-200ms swaps:**
- Use safetensors format (faster than pickle)
- Memory-mapped loading when possible
- Async I/O for non-blocking operations
- Pre-allocate GPU memory when possible

**Swap process:**
1. Save current GPU model to swap buffer (async)
2. Load new model from SSD to GPU (50-200ms)
3. Update cache indexes

### 3. Eviction Policy

**LRU (Least Recently Used) with frequency weighting:**
- Track last access time for each model
- Track access frequency
- Evict least recently used when GPU full
- Formula: `eviction_score = age / frequency`
- Save evicted model to SSD before removing

### 4. Pre-loading Strategy

**Background pre-loading to SSD:**
- Monitor request patterns
- Pre-load popular models to SSD (not GPU - that would require swapping)
- Pre-load during idle time

```rust
// Background task
async fn preload_popular_models(&mut self) -> Result<()> {
    let popular = self.get_popular_models(20).await?;
    
    for model_id in popular {
        // Pre-load to SSD if not present
        if !self.ssd_cache.contains(&model_id) {
            self.ipfs_client.download_to_ssd(&model_id).await?;
        }
    }
    
    Ok(())
}
```

---

## Performance Targets

| Metric | Target | Notes |
|--------|--------|-------|
| **GPU Cache Hit Rate** | >40% | For popular models |
| **SSD Cache Hit Rate** | >90% | Overall cache hit rate |
| **IPFS Fallback** | <5% | Rare models only |
| **P50 Latency** | <100ms | 50% of requests (GPU cached) |
| **P95 Latency** | <500ms | 95% of requests (SSD swap) |
| **P99 Latency** | <2s | 99% of requests (IPFS download) |
| **GPU Utilization** | >80% | Always processing |
| **Swap Time** | 50-200ms | GPU ↔ SSD swap |
| **Models per GPU** | 1 | Simultaneously loaded (100+ accessible via SSD) |

---

## Cost Analysis

**Storage Costs:**
- GPU memory: Included (already have GPU)
- SSD storage: ~$0.10/month per 100GB (can hold 50-100 models, full size)
- IPFS: Free (decentralized)

**No Quantization Costs:**
- No quantization overhead
- No quality loss
- Models remain in original format

**Total Cost:**
- **Per GPU:** ~$1-5/month for SSD storage
- **Per Model:** ~$0.001-0.01/month storage
- **Savings:** 90%+ vs. dedicated GPU per model

---

## Migration Path

### Current State → Solution (Week 1-2)
```
Current: 1 GPU = 1 Model
    ↓
Add SSD cache + fast swapping
    ↓
Result: 1 GPU = 1 Model (GPU) + 100+ Models (SSD, 50-200ms swap)
```

---

## Quick Start Checklist

### Week 1: SSD Cache
- [ ] Set up NVMe SSD storage path
- [ ] Implement `SsdCache` struct
- [ ] Add model save/load to SSD (safetensors format, no compression)
- [ ] Update cache manager to check SSD
- [ ] Test: Load model from SSD (should be 50-200ms)

### Week 2: GPU Cache + Fast Swapping + IPFS
- [ ] Implement `GpuMemoryCache` (single model)
- [ ] Implement `SwapBuffer` (optimized safetensors)
- [ ] Add fast swap logic (GPU ↔ SSD)
- [ ] Integrate IPFS download
- [ ] Implement LRU eviction
- [ ] Test: Full cache hierarchy (GPU → SSD → IPFS)
- [ ] Test: Swap time should be 50-200ms

---

## Conclusion

**The Solution:**
1. **Hierarchical Cache** (GPU → SSD → IPFS) - handles 100+ models
2. **Fast Swapping** (50-200ms) - swap models between GPU and SSD efficiently
3. **No Quantization** - models remain in original format

**Implementation:**
- **Weeks 1-2:** Hierarchical cache with fast swapping

**Result:**
- ✅ **100+ models** accessible per GPU (via SSD)
- ✅ **1 model** simultaneously in GPU (full precision)
- ✅ **0ms latency** for cached models in GPU
- ✅ **50-200ms latency** for models in SSD (fast swap)
- ✅ **No quality loss** (no quantization/compression)
- ✅ **Cost-effective** scaling to thousands of models

**This breaks the 1 GPU = 1 Model constraint by enabling fast access to 100+ models via SSD.**

---

*Last Updated: 2025-01-28*
*Status: Actionable Implementation Plan - No Quantization/Compression*
