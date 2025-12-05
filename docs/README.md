# Documentation Index

Welcome to the Decentralized Compute Cluster documentation. This index provides an organized guide to all documentation.

> 🎯 **New here?** See [**START_HERE.md**](./START_HERE.md) for quick navigation to the right document for your role.

---

## 📚 Quick Start

### 🎯 Start Here: SDK & CLI First
> **This is a decentralized system** - there is no centralized webapp. Users interact via SDK or CLI directly with the blockchain.

**For Developers Building the Platform**:
- **[SDK & CLI Core Strategy](./SDK_CLI_CORE_STRATEGY.md)** - 🎯 **START HERE**: Focused implementation guide (MVP in 4 weeks)

**For Understanding the Complete Vision**:
- **[SDK & CLI Strategy](./SDK_CLI_STRATEGY.md)** - ⭐ Complete strategy, context, and long-term vision
- **[CLI Guide](./CLI_GUIDE.md)** - ⭐ Complete CLI reference with all commands and examples

**For Using the Platform** (once built):
- **[SDK Documentation](../sdk/python/README.md)** - Python SDK usage and examples
- **[Project Flow](./PROJECT_FLOW.md)** - End-to-end decentralized flow

### For Users: Generate Images
```bash
# Install SDK
pip install inference-api

# Use it (wallet created automatically)
from inference_api import ModelAPI
result = ModelAPI().generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a sunset'
)
```

**Or use CLI**:
```bash
cargo install inference-cli
inference-cli init
inference-cli generate --model ... --prompt "..."
```

### For Providers: Run GPU Node
```bash
# Install and start provider
cargo install inference-cli
inference-cli provider start --gpu A100 --min-price 0.01
```

### Understanding the System
- **[SDK & CLI Core Strategy](./SDK_CLI_CORE_STRATEGY.md)** - 🎯 **Implementation guide** (MVP focus)
- **[SDK & CLI Strategy](./SDK_CLI_STRATEGY.md)** - ⭐ **Complete vision and strategy**
- **[Project Flow](./PROJECT_FLOW.md)** - End-to-end system flow (decentralized)
- **[Provider Guide](./PROVIDER_GUIDE.md)** - How to run a provider node

## 🏗️ Architecture

### Decentralized Architecture (SDK/CLI First)
- **[SDK & CLI Core Strategy](./SDK_CLI_CORE_STRATEGY.md)** - 🎯 **START HERE**: Focused implementation guide
- **[SDK & CLI Strategy](./SDK_CLI_STRATEGY.md)** - ⭐ **Complete decentralized strategy and vision**
- **[Project Flow](./PROJECT_FLOW.md)** - ⭐ **End-to-end decentralized flow**
- **[CLI Guide](./CLI_GUIDE.md)** - Complete CLI reference

### Core Architecture
- **[Modal Mirror Architecture](./architecture/MODAL_MIRROR_ARCHITECTURE.md)** - Modal-compatible architecture
- **[Features Overview](./architecture/FEATURES.md)** - Complete feature summary
- **[Hands-Free Developer Experience](./architecture/HANDS_FREE_DEVELOPER_EXPERIENCE.md)** - Zero-config developer experience

### Legacy Architecture (Pre-Decentralization)
- **[System Architecture Overview](./tasks-mvp/SYSTEM_ARCHITECTURE.md)** - Original centralized architecture
- **[Coordination Layer](./tasks-mvp/COORDINATION_LAYER.md)** - Original coordination architecture
- **[Container Orchestrator](./architecture/CONTAINER_ORCHESTRATOR.md)** - Container services (optional)

## 🔗 Integration

### Core Integration
- **[Solana-Cloud Run Integration](./integration/SOLANA_CLOUDRUN_INTEGRATION.md)** - Blockchain and serverless coordination (optional)
- **[Containerized Services](./integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - ComfyUI and service integration (optional)

### Payment & Cost Management
- **[Layered Payment Approach](./integration/LAYERED_PAYMENT_APPROACH.md)** - Three-layer payment architecture
- **[Coinbase Payment Comparison](./integration/COINBASE_PAYMENT_COMPARISON.md)** - Payment options comparison
- **[Coordination-Payment Integration](./integration/COORDINATION_PAYMENT_INTEGRATION.md)** - How payments work with coordination

### ⚠️ Centralized Webapp (Legacy/Optional)
> **Note**: These docs describe a centralized webapp approach which **contradicts decentralization**. 
> For true decentralization, use SDK/CLI instead.

- **[Django SaaS Web App Investigation](./integration/DJANGO_SAAS_WEBAPP_INVESTIGATION.md)** - ⚠️ Centralized webapp (not recommended)
- **[Django Web App Quick Start](./integration/DJANGO_WEBAPP_QUICKSTART.md)** - ⚠️ Centralized approach
- **[Web App Options Comparison](./integration/WEBAPP_OPTIONS_COMPARISON.md)** - ⚠️ Legacy comparison

**Recommended**: Use [SDK](../sdk/python/README.md) or [CLI](./CLI_GUIDE.md) for decentralized access

## 🚀 Deployment

- **[Git Setup](../GIT_SETUP.md)** - Git repository setup and configuration

## 📋 Current Status & Roadmap

### Current Focus: SDK & CLI Development
- ✅ SDK & CLI strategy defined and refined
- ✅ CLI specification complete
- ✅ MVP scope clearly defined (4-week target)
- 🔄 Python SDK implementation (Phase 1)
- 🔄 CLI tool development (Rust, Phase 2)
- 🔄 Solana program deployment
- 🔄 Provider node implementation (Phase 3)

See **[SDK & CLI Core Strategy](./SDK_CLI_CORE_STRATEGY.md)** for focused implementation roadmap.

### Legacy Documentation
- **[Version 1.2 Features](./roadmap/V1.2_FEATURES.md)** - Legacy: Original v1.2 features
- **[Version 1.2 Roadmap](./roadmap/V1.2_ROADMAP.md)** - Legacy: Original roadmap
- **[Legacy Documentation](./legacy/)** - Historical documentation

## 📖 Documentation Structure

```
docs/
├── README.md (this file)
├── PROJECT_FLOW.md        # ⭐ Complete project flow and architecture overview
├── PROVIDER_GUIDE.md      # ⭐ Complete guide for providers
├── tasks/                 # ⭐ Action-oriented task documentation
├── tasks-provider/        # ⭐ Simplified provider-specific tasks
│   ├── README.md
│   ├── 01-setup/         # Setup and configuration tasks
│   ├── 02-build/         # Building functions and workflows
│   ├── 03-deploy/        # Deployment tasks
│   ├── 04-integrate/     # Service integration tasks
│   ├── 05-manage/        # Management and monitoring tasks
│   └── 06-develop/       # Development and testing tasks
├── architecture/          # System architecture documentation
│   ├── MODAL_MIRROR_ARCHITECTURE.md
│   ├── DX_IMPLEMENTATION_PLAN.md
│   ├── HANDS_FREE_DEVELOPER_EXPERIENCE.md
│   ├── FEATURES.md
│   └── CONTAINER_ORCHESTRATOR.md
├── integration/           # Integration guides
│   ├── SOLANA_CLOUDRUN_INTEGRATION.md
│   ├── CONTAINERIZED_SERVICES_INTEGRATION.md
│   ├── LAYERED_PAYMENT_APPROACH.md  # ⭐ Current payment architecture
│   ├── COINBASE_PAYMENT_COMPARISON.md
│   ├── DJANGO_SAAS_WEBAPP_INVESTIGATION.md  # ⭐ Complete web app investigation
│   ├── DJANGO_WEBAPP_QUICKSTART.md          # ⭐ 2-hour quick start guide
│   └── WEBAPP_OPTIONS_COMPARISON.md         # Comparison of approaches
├── deployment/            # Deployment guides
│   └── (future deployment docs)
├── roadmap/              # Roadmap and planning
│   ├── V1.2_FEATURES.md
│   └── V1.2_ROADMAP.md
└── legacy/               # Legacy documentation
    ├── ARCHITECTURE.md
    ├── DOCS.md
    ├── PLAN.md
    ├── README.md
    └── unachievable/     # Unachievable/aspirational features
        ├── FEATURES_V1.md
        ├── IMPLEMENTATION.md
        ├── INFERENCE_FOCUSED_ARCHITECTURE.md
        └── README.md
```

## 🎯 Current Status

**SDK & CLI Development Phase**

- **Focus**: Building decentralized SDK and CLI as primary interfaces
- **Architecture**: No centralized webapp - peer-to-peer via blockchain
- **Current**:
  - ✅ Strategy defined ([SDK & CLI Strategy](./SDK_CLI_STRATEGY.md))
  - ✅ CLI specification complete ([CLI Guide](./CLI_GUIDE.md))
  - 🔄 Python SDK implementation
  - 🔄 CLI tool development (Rust)
  - 🔄 Solana program deployment
  - 🔄 Provider node implementation

**Philosophy**: Truly decentralized - no central webapp, no intermediary, no single point of failure.

## 🔍 Finding Documentation

### By Use Case

**I want to generate images (User)**
1. Install SDK: `pip install inference-api` (once published)
2. Follow [SDK README](../sdk/python/README.md) - Usage examples
3. Or use [CLI Guide](./CLI_GUIDE.md) - Command-line interface
4. Read [SDK & CLI Core Strategy](./SDK_CLI_CORE_STRATEGY.md) for understanding

**I want to run a GPU provider node**
1. Read [Provider Guide](./PROVIDER_GUIDE.md) - Complete provider documentation
2. Install CLI: `cargo install inference-cli`
3. Start provider: `inference-cli provider start --gpu A100`

**I want to understand the architecture**
1. Start with [SDK & CLI Core Strategy](./SDK_CLI_CORE_STRATEGY.md) - Focused implementation (developers)
2. Or read [SDK & CLI Strategy](./SDK_CLI_STRATEGY.md) - Complete vision (stakeholders)
3. Then [Project Flow](./PROJECT_FLOW.md) - How it works end-to-end
4. Review [Modal Mirror Architecture](./architecture/MODAL_MIRROR_ARCHITECTURE.md) - Technical details

**I want to integrate into my app**
1. Install SDK: `pip install inference-api`
2. Read [SDK README](../sdk/python/README.md) - Integration examples
3. Check [Project Flow](./PROJECT_FLOW.md) - Understanding the flow

### By Use Case

**First-Time Setup**
1. Start with [Initial Setup](./tasks/01-setup/INITIAL_SETUP.md)
2. Configure [Environment](./tasks/01-setup/ENVIRONMENT_CONFIG.md)
3. Create your [First Function](./tasks/02-build/CREATE_INFERENCE_FUNCTIONS.md)

**Setting Up Services**
1. [Integrate ComfyUI](./tasks/04-integrate/INTEGRATE_COMFYUI.md)
2. [Setup Payment System](./tasks/04-integrate/SETUP_PAYMENT_SYSTEM.md)
3. [Deploy to Cloud Run](./tasks/03-deploy/DEPLOY_TO_CLOUDRUN.md) - ⭐ Serverless deployment (recommended)
4. [Deploy Containerized Services](./tasks/03-deploy/DEPLOY_CONTAINERIZED_SERVICES.md) - Docker deployment

**Managing Production**
1. [Manage Costs](./tasks/05-manage/MANAGE_COSTS.md)
2. [Monitor Services](./tasks/05-manage/MONITOR_SERVICES.md)
3. Review [Layered Payment Approach](./integration/LAYERED_PAYMENT_APPROACH.md) - Current payment architecture

**Planning Development**
1. Review [Version 1.2 Roadmap](./roadmap/V1.2_ROADMAP.md)
2. Check [Version 1.2 Features](./roadmap/V1.2_FEATURES.md)
3. Understand [Architecture](./architecture/MODAL_MIRROR_ARCHITECTURE.md)

## 📋 Recent Updates

- **December 4, 2025**: Created focused `SDK_CLI_CORE_STRATEGY.md` for implementation
- **December 4, 2025**: Added `START_HERE.md` navigation guide
- **December 4, 2025**: Created `REFINEMENT_SUMMARY.md` explaining the refinement
- See [REFINEMENT_SUMMARY.md](./REFINEMENT_SUMMARY.md) for details

---

## 📝 Contributing to Documentation

When adding new documentation:

1. **Place in appropriate directory**:
   - SDK/CLI docs → `docs/` (top level)
   - Architecture docs → `docs/architecture/`
   - Integration guides → `docs/integration/`
   - Legacy/centralized approaches → `docs/integration/` (marked with ⚠️)

2. **Update this index** with links to new documentation

3. **Follow decentralization principles**:
   - Emphasize peer-to-peer operation
   - Avoid centralized webapp approaches
   - Prioritize SDK/CLI usage

4. **Naming conventions**:
   - Use UPPERCASE_WITH_UNDERSCORES.md
   - Use descriptive, clear titles

## 🔄 Documentation Updates

- **Last Updated**: December 4, 2025
- **Architecture**: Decentralized (SDK & CLI First)
- **Status**: Refined strategy with focused implementation guide
- **Latest**: Created `SDK_CLI_CORE_STRATEGY.md` for clear MVP focus

---

## 📚 Documentation Priorities

1. **🎯 For Implementation**: [SDK & CLI Core Strategy](./SDK_CLI_CORE_STRATEGY.md) - Start here to build
2. **⭐ For Context**: [SDK & CLI Strategy](./SDK_CLI_STRATEGY.md) - Complete vision and strategy
3. **📖 Reference**: [CLI Guide](./CLI_GUIDE.md), [SDK README](../sdk/python/README.md)
4. **🏗️ Architecture**: [Project Flow](./PROJECT_FLOW.md), [Modal Mirror](./architecture/MODAL_MIRROR_ARCHITECTURE.md)
5. **💻 For Providers**: [Provider Guide](./PROVIDER_GUIDE.md)
6. **⚠️ Legacy**: Webapp-related docs (not recommended for decentralized use)

---

For questions or contributions, please refer to the main [README.md](../README.md).

