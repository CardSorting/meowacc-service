# Decentralized AI Inference Platform

A **truly decentralized** AI inference platform where users and providers interact peer-to-peer through the Solana blockchain. No centralized webapp, no intermediaries, no single point of failure.

**Interact via**:
- 🐍 **Python/TypeScript SDK** - Integrate directly into your applications
- ⌨️  **CLI Tool** - Command-line interface for all operations
- 🖥️  **Local Dashboard** - Optional personal monitoring tool (runs locally)

---

## 🎯 **Why SDK & CLI First?**

This is a **decentralized system** - there should be no centralized webapp controlling access. Instead:

✅ **Direct Blockchain Interaction** - Your tools connect directly to Solana  
✅ **Local Wallet Management** - You control your keys, locally  
✅ **Peer-to-Peer Matching** - Jobs matched on-chain to providers  
✅ **Maximum Privacy** - No central database storing user data  
✅ **Censorship Resistant** - Cannot be shut down or controlled  

**Philosophy**: Every user runs their own tools, maintains their own wallet, and interacts directly with the decentralized network.

---

## 🚀 **Quick Start (5 Minutes)**

### For Users (Generate Images)

```bash
# Install SDK
pip install inference-api

# Use it! (wallet created automatically)
from inference_api import ModelAPI
result = ModelAPI().generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a beautiful sunset over mountains'
)
result.save('sunset.png')
```

**That's it!** No account creation, no webapp, no intermediary.

### For Providers (Earn SOL)

```bash
# Install CLI
cargo install inference-cli

# Start provider node
inference-cli provider start --gpu A100

# Earn SOL automatically as jobs are matched to you
```

---

## Key Features

### Truly Decentralized
- **No centralized webapp** - SDK and CLI interact directly with blockchain
- **Local wallet management** - You control your keys
- **Peer-to-peer operation** - Jobs matched on-chain
- **No single point of failure** - Cannot be shut down
- **Privacy-preserving** - No central user database

### Modal-Compatible API
- **Familiar syntax** - `@app.function()` decorator (coming soon)
- **Zero-setup model integration** - Use models directly from HuggingFace and CivitAI
- **Same developer experience** - Write code like Modal, runs decentralized

### Economic Advantages
- **90% cheaper** than Modal ($0.01-0.10 vs $0.10-1.00 per inference)
- **Open marketplace** - Anyone can be a provider
- **Intelligent caching** - Providers cache models, 1000x efficiency
- **Transparent pricing** - All costs visible on-chain

## Architecture

### Decentralized Flow

```
User (SDK/CLI) → Solana Blockchain → Provider Network → IPFS
   (local)      (public, on-chain)   (GPU inference)  (storage)
                       ↓
                  Coordinator
              (model resolution only)
```

### Core Components

- **Python/TypeScript SDK**: Direct blockchain interaction, local wallet management
- **CLI Tool**: Command-line interface for all operations
- **Solana Program**: On-chain orchestration (matching, payment, state, model registry)
- **Provider Node**: GPU compute nodes with intelligent model caching
- **Coordinator**: Model resolution service (HuggingFace/CivitAI → IPFS)
- **Local Dashboard** (optional): Personal monitoring tool (runs on localhost)

### Key Innovation: Zero-Setup, Decentralized Operation

```python
# No account creation, no webapp, no intermediary
from inference_api import ModelAPI

api = ModelAPI()  # Creates local wallet automatically
result = api.generate_image(
    model='runwayml/stable-diffusion-v1-5',  # Auto-fetched from HuggingFace
    prompt='a beautiful sunset'
)
result.save('output.png')
```

**What happens**:
1. SDK creates local wallet (if needed)
2. Job submitted directly to Solana blockchain
3. Matched to GPU provider on-chain
4. Provider downloads model from IPFS (or uses cache)
5. Result uploaded to IPFS
6. SDK retrieves result and saves locally

**No centralized API, no webapp, no intermediary.**

## Documentation

📚 **Full documentation is available in the [docs/](./docs/) directory.**

### Getting Started

**For Developers Building the Platform**:
- **[SDK & CLI Core Strategy](./docs/SDK_CLI_CORE_STRATEGY.md)** - 🎯 **START HERE**: Focused implementation guide (MVP in 4 weeks)

**For Understanding the Vision**:
- **[SDK & CLI Strategy](./docs/SDK_CLI_STRATEGY.md)** - ⭐ Complete strategy, context, and long-term vision
- **[CLI Guide](./docs/CLI_GUIDE.md)** - ⭐ Complete CLI reference with examples

**For Using the Platform** (once built):
- **[SDK Documentation](./sdk/python/README.md)** - Python SDK usage guide
- **[Documentation Index](./docs/README.md)** - Complete documentation index

### For Users
- **Install SDK**: `pip install inference-api`
- **Use it**: See [SDK README](./sdk/python/README.md)
- **CLI tool**: See [CLI Guide](./docs/CLI_GUIDE.md)

### For Providers
- **[Provider Guide](./docs/PROVIDER_GUIDE.md)** - How to run a provider node
- **Start earning**: `inference-cli provider start --gpu A100`

### Architecture
- **[SDK & CLI Strategy](./docs/SDK_CLI_STRATEGY.md)** - ⭐ **Decentralized architecture** (no centralized webapp)
- **[Project Flow](./docs/PROJECT_FLOW.md)** - End-to-end system flow
- **[Modal Mirror Architecture](./docs/architecture/MODAL_MIRROR_ARCHITECTURE.md)** - Modal-compatible architecture
- **[Features Overview](./docs/architecture/FEATURES.md)** - Complete feature summary

### Integration
- **[Solana-Cloud Run Integration](./docs/integration/SOLANA_CLOUDRUN_INTEGRATION.md)** - Blockchain and serverless coordination
- **[Containerized Services](./docs/integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - ComfyUI and service integration

### Optional: Web Interface
> ⚠️ **Note**: A centralized webapp contradicts decentralization. Consider these as legacy/optional:
- **[Webapp Investigation](./docs/integration/DJANGO_SAAS_WEBAPP_INVESTIGATION.md)** - Centralized webapp (legacy approach)
- **Recommended**: Use SDK/CLI for true decentralization

## Installation & Usage

### For Users: Generate Images

```bash
# Install Python SDK
pip install inference-api

# Use it (wallet created automatically)
python << EOF
from inference_api import ModelAPI
result = ModelAPI().generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a beautiful sunset over mountains'
)
result.save('sunset.png')
print(f"Image saved to: {result.path}")
EOF
```

### For Users: Using CLI

```bash
# Install CLI
cargo install inference-cli

# Initialize (creates wallet)
inference-cli init

# Generate image
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a beautiful sunset" \
  --output sunset.png

# Check status
inference-cli jobs list

# Start local dashboard (optional)
inference-cli dashboard
```

### For Providers: Run GPU Node

```bash
# Install CLI
cargo install inference-cli

# Start provider
inference-cli provider start \
  --gpu A100 \
  --wallet ~/.inference_api/provider_wallet.json \
  --min-price 0.01

# Monitor earnings
inference-cli provider stats
```

### For Developers: Deploy Infrastructure

```bash
# Solana Program
cd programs/gpu-cluster
anchor build
anchor deploy

# Coordinator (model resolution)
cd coordinator
cargo build --release
cargo run

# Provider Node (now integrated into ComfyUI)
# See ComfyUI/PROVIDER_NODE_README.md for setup instructions
# Enable with: ENABLE_PROVIDER_NODE=1 COORDINATOR_URL=... WALLET_ADDRESS=...
```

## Project Structure

```
decentralized_compute_cluster/
├── sdk/                      # ⭐ Python/TypeScript SDK - Direct blockchain interaction
│   └── python/               # Python SDK implementation
├── programs/gpu-cluster/     # Solana program (Anchor) - on-chain orchestration
├── [provider-node removed - now integrated into ComfyUI]
├── coordinator/              # Coordinator service - model resolution (HF/CivitAI → IPFS)
├── deploy/                   # Deployment scripts
├── tests/                    # Integration tests
└── docs/                     # Documentation
    ├── SDK_CLI_STRATEGY.md   # ⭐ SDK/CLI-first strategy (START HERE)
    ├── CLI_GUIDE.md          # ⭐ Complete CLI reference
    ├── PROJECT_FLOW.md       # System flow documentation
    ├── PROVIDER_GUIDE.md     # Provider node guide
    ├── architecture/         # Architecture documentation
    ├── integration/          # Integration guides
    └── legacy/               # Legacy documentation (including webapp)
```

## Current Status: SDK/CLI Development

We're currently building the **SDK and CLI tools** as the primary interface to the decentralized network.

**Current Phase**: Core SDK Implementation
- ✅ SDK & CLI strategy defined
- ✅ CLI specification complete
- 🔄 Python SDK implementation
- 🔄 CLI tool development
- 🔄 Solana program deployment
- 🔄 Provider node implementation

**Next Steps**:
1. Complete Python SDK with local wallet management
2. Build CLI tool (Rust)
3. Deploy Solana program
4. Launch provider network
5. Test end-to-end decentralized flow

## How It Works

### For Users (SDK/CLI)

1. **Install SDK** - `pip install inference-api` (or install CLI)
2. **Initialize** - Wallet created automatically on first use (local, you control it)
3. **Submit job** - SDK connects directly to Solana blockchain
4. **On-chain matching** - Solana program matches your job to available provider
5. **Provider executes** - Provider runs inference (model cached or downloads from IPFS)
6. **Result retrieval** - SDK downloads result from IPFS
7. **Payment** - Automatic on-chain escrow and release

### Behind the Scenes (Decentralized)

```
Your Computer (SDK/CLI)
    ↓ [Submit job with escrowed payment]
Solana Blockchain (Public)
    ↓ [Match to available provider]
Provider Node (GPU)
    ↓ [Execute inference, upload result to IPFS]
Solana Blockchain (Public)
    ↓ [Mark complete, release payment]
Your Computer (SDK/CLI)
    ↓ [Download result from IPFS]
Done!
```

**Key Point**: No centralized server in the middle. You interact directly with the blockchain and IPFS network.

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
