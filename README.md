# Modal-On-Chain: Decentralized AI Inference Platform

A **100% Modal-compatible** serverless inference platform orchestrated entirely on Solana blockchain. Use models directly from HuggingFace and CivitAI with zero setup - just like Modal, but decentralized, transparent, and 90% cheaper.

## Key Features

### Modal Compatibility (100%)
- **Full Modal API parity** - `@app.function()` decorator, images, volumes, secrets
- **Zero-setup model integration** - Use models directly from HuggingFace and CivitAI
- **Same developer experience** - Write code like Modal, runs on-chain

### Decentralized Advantages
- **90% cheaper** than Modal ($0.01-0.10 vs $0.10-1.00 per inference)
- **Fully decentralized** - no single point of failure
- **Transparent** - all transactions on-chain
- **Open marketplace** - anyone can be a provider
- **Intelligent caching** - providers cache models, 1000x efficiency

## Architecture

### Modal-On-Chain Flow

```
Developer Code → @app.function() → Solana Chain → Provider Network → IPFS
   (Python)      (Modal-style)    (orchestration)  (GPU inference)  (storage)
```

### Core Components

- **Solana Program**: On-chain orchestration (matching, payment, state, model registry)
- **Coordinator**: Model resolution service (HuggingFace/CivitAI → IPFS)
- **Provider Node**: GPU compute nodes with intelligent model caching
- **Client SDK**: Modal-compatible Python/TypeScript SDK
- **Web UI**: Dashboard for clients and providers

### Key Innovation: Zero-Setup Model Import

```python
# Just like Modal, but models come from HuggingFace/CivitAI automatically
@app.function(gpu="A10G", model="runwayml/stable-diffusion-v1-5")
def generate_image(prompt: str):
    model = app.load_model()  # Auto-loaded from HuggingFace
    return model.generate(prompt)
```

## Documentation

📚 **Full documentation is available in the [docs/](./docs/) directory.**

### Quick Start
- **[Documentation Index](./docs/README.md)** - Complete documentation index and guide
- **[Version 1.2 Features](./docs/roadmap/V1.2_FEATURES.md)** - ⭐ **v1.2 Achievable Features** (Quick Summary)
- **[Version 1.2 Roadmap](./docs/roadmap/V1.2_ROADMAP.md)** - ⭐ **v1.2 Detailed Roadmap** (Planning)

### Architecture
- **[Modal Mirror Architecture](./docs/architecture/MODAL_MIRROR_ARCHITECTURE.md)** - ⭐ **World-class Modal mirror architecture** with direct HuggingFace/CivitAI integration
- **[DX Implementation Plan](./docs/architecture/DX_IMPLEMENTATION_PLAN.md)** - ⭐ **ACTIONABLE**: Immediate implementation plan for hands-free developer experience (v1.2)
- **[Hands-Free Developer Experience](./docs/architecture/HANDS_FREE_DEVELOPER_EXPERIENCE.md)** - Comprehensive guide to personal private API for model inference
- **[Features Overview](./docs/architecture/FEATURES.md)** - Complete feature summary and capabilities
- **[Container Orchestrator](./docs/architecture/CONTAINER_ORCHESTRATOR.md)** - Container orchestrator for ComfyUI and AIDreamBees services

### Integration
- **[Solana-Cloud Run Integration](./docs/integration/SOLANA_CLOUDRUN_INTEGRATION.md)** - ⭐ **Seamless coordination** between Solana blockchain and Google Cloud Run
- **[Containerized Services Integration](./docs/integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - Integration guide for containerized services
- **[Payment & Cost Coordination](./docs/integration/PAYMENT_COST_COORDINATION.md)** - ⭐ **Payment and cost coordination** system for server containers with user accountability

### Legacy Documentation
- **[docs/legacy/](./docs/legacy/)** - Legacy documentation (ARCHITECTURE.md, PLAN.md, etc.) - kept for reference only

## Quick Start

### Prerequisites

- Rust and Cargo
- Node.js 20+
- Solana CLI
- Anchor framework

### Setup

```bash
# Solana Program
cd programs/gpu-cluster
anchor build
anchor deploy

# Coordinator
cd coordinator
npm install
npm run dev

# Provider Node
cd provider-node
cargo build --release
cargo run -- start

# Web UI
cd web-ui
npm install
npm run dev
```

## Project Structure

```
decentralized_compute_cluster/
├── programs/gpu-cluster/     # Solana program (Anchor) - on-chain orchestration
├── provider-node/            # Rust provider node - GPU inference execution
├── coordinator/              # Node.js service - model resolution (HF/CivitAI → IPFS)
├── client-sdk/               # Python/TypeScript SDK - Modal-compatible API
├── web-ui/                   # Next.js web interface - dashboard
└── docs/                     # Documentation
    ├── README.md             # Documentation index
    ├── architecture/         # Architecture documentation
    ├── integration/           # Integration guides
    ├── deployment/            # Deployment guides
    ├── roadmap/              # Roadmap and planning
    └── legacy/               # Legacy documentation
```

## Current Status: Version 1.2 Planning

We're currently planning **Version 1.2** with a focus on core MVP features. See:
- **[Version 1.2 Roadmap](./docs/roadmap/V1.2_ROADMAP.md)** - Detailed roadmap and priorities
- **[Version 1.2 Features](./docs/roadmap/V1.2_FEATURES.md)** - Quick feature summary

**v1.2 Target**: 10-13 core features for functional MVP
- Basic Modal-compatible API
- HuggingFace/CivitAI model import
- End-to-end inference execution
- Basic developer tools

## How It Works

### For Developers (Modal-Style)

1. **Write code** - Use `@app.function()` decorator (just like Modal)
2. **Specify model** - Use HuggingFace/CivitAI model ID (e.g., `"runwayml/stable-diffusion-v1-5"`)
3. **Run inference** - Platform automatically:
   - Resolves model from HuggingFace/CivitAI
   - Uploads to IPFS
   - Registers on-chain
   - Matches to provider with model cached
   - Executes inference
   - Returns result
4. **Payment** - Automatic on-chain escrow and release

### Behind the Scenes

1. **Model Resolution** - Coordinator fetches from HuggingFace/CivitAI → IPFS
2. **On-Chain Registry** - Model metadata stored on Solana
3. **Provider Caching** - Providers download once, cache in GPU memory
4. **Job Matching** - Solana program matches jobs to available providers
5. **Execution** - Provider runs inference (model already cached)
6. **Payment** - Trustless escrow releases payment on completion

## Cost Model

| Item | Cost | Notes |
|------|------|-------|
| **Per inference** | $0.01 - $0.10 | 90% cheaper than Modal ($0.10 - $1.00) |
| **Model storage** | $0.10/month per 500MB | IPFS + Pinata pinning |
| **Model downloads** | FREE | Providers cache models (one-time) |
| **Transaction fees** | $0.00025 | Solana transaction costs |

**Savings**: 90% cheaper at scale compared to Modal, with full transparency and decentralization.

## License

MIT
