# Documentation Index

Welcome to the Decentralized Compute Cluster documentation. This index provides an organized guide to all documentation.

## 📚 Quick Start

- **[Getting Started](../README.md)** - Main project README with quick start guide
- **[Version 1.2 Features](./roadmap/V1.2_FEATURES.md)** - Quick feature summary
- **[Version 1.2 Roadmap](./roadmap/V1.2_ROADMAP.md)** - Detailed roadmap and planning

## 🏗️ Architecture

### Core Architecture
- **[Modal Mirror Architecture](./architecture/MODAL_MIRROR_ARCHITECTURE.md)** - World-class Modal mirror architecture with direct HuggingFace/CivitAI integration
- **[Features Overview](./architecture/FEATURES.md)** - Complete feature summary and capabilities

### Service Architecture
- **[Container Orchestrator](./architecture/CONTAINER_ORCHESTRATOR.md)** - Container orchestrator for managing ComfyUI and AIDreamBees services
- **[Containerized Services Integration](./integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - Integration guide for containerized services

## 🔗 Integration

### Platform Integration
- **[Solana-Cloud Run Integration](./integration/SOLANA_CLOUDRUN_INTEGRATION.md)** - Seamless coordination between Solana blockchain and Google Cloud Run
- **[Containerized Services](./integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - How to integrate ComfyUI and AIDreamBees as containerized services

### Payment & Cost Management
- **[Payment & Cost Coordination](./integration/PAYMENT_COST_COORDINATION.md)** - Payment and cost coordination system for server containers with user accountability

## 🚀 Deployment

- **[Git Setup](../GIT_SETUP.md)** - Git repository setup and configuration

## 📋 Roadmap & Planning

### Current Version (v1.2)
- **[Version 1.2 Features](./roadmap/V1.2_FEATURES.md)** - Quick summary of v1.2 achievable features
- **[Version 1.2 Roadmap](./roadmap/V1.2_ROADMAP.md)** - Detailed roadmap, priorities, and implementation plan

### Legacy Documentation
- **[Legacy Documentation](./legacy/)** - Historical documentation from earlier versions

## 📖 Documentation Structure

```
docs/
├── README.md (this file)
├── architecture/          # System architecture documentation
│   ├── MODAL_MIRROR_ARCHITECTURE.md
│   ├── FEATURES.md
│   └── CONTAINER_ORCHESTRATOR.md
├── integration/           # Integration guides
│   ├── SOLANA_CLOUDRUN_INTEGRATION.md
│   ├── CONTAINERIZED_SERVICES_INTEGRATION.md
│   └── PAYMENT_COST_COORDINATION.md
├── deployment/            # Deployment guides
│   └── (future deployment docs)
├── roadmap/              # Roadmap and planning
│   ├── V1.2_FEATURES.md
│   └── V1.2_ROADMAP.md
└── legacy/               # Legacy documentation
    ├── ARCHITECTURE.md
    ├── DOCS.md
    ├── FEATURES_V1.md
    ├── IMPLEMENTATION.md
    ├── INFERENCE_FOCUSED_ARCHITECTURE.md
    ├── PLAN.md
    └── README.md
```

## 🎯 Current Status

**Version 1.2 - Planning Phase**

- **Focus**: Core MVP features for functional platform
- **Timeline**: 13-20 weeks
- **Team**: 2-3 developers
- **Target**: 10-13 core features

See [Version 1.2 Roadmap](./roadmap/V1.2_ROADMAP.md) for detailed planning.

## 🔍 Finding Documentation

### By Topic

**Architecture & Design**
- Start with [Modal Mirror Architecture](./architecture/MODAL_MIRROR_ARCHITECTURE.md)
- Review [Features Overview](./architecture/FEATURES.md)
- Understand [Container Orchestrator](./architecture/CONTAINER_ORCHESTRATOR.md)

**Integration**
- [Solana-Cloud Run Integration](./integration/SOLANA_CLOUDRUN_INTEGRATION.md)
- [Containerized Services](./integration/CONTAINERIZED_SERVICES_INTEGRATION.md)
- [Payment & Cost Coordination](./integration/PAYMENT_COST_COORDINATION.md)

**Planning & Roadmap**
- [Version 1.2 Features](./roadmap/V1.2_FEATURES.md)
- [Version 1.2 Roadmap](./roadmap/V1.2_ROADMAP.md)

### By Use Case

**Setting Up Services**
1. Read [Containerized Services Integration](./integration/CONTAINERIZED_SERVICES_INTEGRATION.md)
2. Review [Container Orchestrator](./architecture/CONTAINER_ORCHESTRATOR.md)
3. Configure [Solana-Cloud Run Integration](./integration/SOLANA_CLOUDRUN_INTEGRATION.md)

**Understanding Payments**
1. Start with [Payment & Cost Coordination](./integration/PAYMENT_COST_COORDINATION.md)
2. Review payment flow in [Solana-Cloud Run Integration](./integration/SOLANA_CLOUDRUN_INTEGRATION.md)

**Planning Development**
1. Review [Version 1.2 Roadmap](./roadmap/V1.2_ROADMAP.md)
2. Check [Version 1.2 Features](./roadmap/V1.2_FEATURES.md)
3. Understand [Architecture](./architecture/MODAL_MIRROR_ARCHITECTURE.md)

## 📝 Contributing to Documentation

When adding new documentation:

1. **Place in appropriate directory**:
   - Architecture docs → `docs/architecture/`
   - Integration guides → `docs/integration/`
   - Deployment guides → `docs/deployment/`
   - Roadmap/planning → `docs/roadmap/`

2. **Update this index** with links to new documentation

3. **Follow naming conventions**:
   - Use UPPERCASE_WITH_UNDERSCORES.md for file names
   - Use descriptive, clear titles

4. **Include in README.md** if it's a major feature

## 🔄 Documentation Updates

- **Last Updated**: 2025-01-28
- **Current Version**: 1.2 (Planning)
- **Documentation Status**: Active development

---

For questions or contributions, please refer to the main [README.md](../README.md).

