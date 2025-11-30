# Documentation Index

## Quick Start

- **[README.md](./README.md)** - Start here! Overview and quick start guide
- **[ARCHITECTURE.md](./ARCHITECTURE.md)** - Complete architecture documentation

## Core Documentation

### Architecture
- **[ARCHITECTURE.md](./ARCHITECTURE.md)** - System architecture, design decisions, cost model
  - High-level overview
  - Component descriptions
  - Data flows
  - Cost economics
  - Comparison to alternatives

### Implementation
- **[IMPLEMENTATION.md](./IMPLEMENTATION.md)** - Step-by-step implementation guide
  - Storage setup
  - Solana program code
  - Provider node implementation
  - Client SDK usage
  - Testing and deployment

### Reference
- **[PLAN.md](./PLAN.md)** - Original project plan (reference)
- **[INFERENCE_FOCUSED_ARCHITECTURE.md](./INFERENCE_FOCUSED_ARCHITECTURE.md)** - Legacy implementation details (may be outdated)

## Documentation Structure

```
docs/
├── README.md                    # Project overview
├── ARCHITECTURE.md              # System architecture (main doc)
├── IMPLEMENTATION.md            # Implementation guide
├── PLAN.md                      # Original plan (reference)
└── INFERENCE_FOCUSED_ARCHITECTURE.md  # Legacy (deprecated)
```

## Reading Order

1. **README.md** - Get overview and quick start
2. **ARCHITECTURE.md** - Understand the system design
3. **IMPLEMENTATION.md** - Start building

## Key Concepts

- **Inference-only**: Focus on running inference, not training
- **Model caching**: Providers load models once, reuse many times
- **On-chain orchestration**: All matching and payment on Solana
- **Simple storage**: IPFS for models, temporary IPFS for I/O

---

*Last Updated: 2025-01-28*

