# Centralized GPU Cluster on Solana - Version 1 POC Plan

## Architecture Overview

A centralized GPU compute marketplace (v1) where:
- **GPU Providers** register their hardware on-chain
- **Clients** submit AI/ML training/inference jobs on-chain
- **Solana blockchain** orchestrates everything: job matching, assignment, state management, and payments
- **Centralized coordinator** (optional) only monitors and provides job payload delivery (not matching logic)
- All orchestration logic lives in the Solana program

## Core Components

### 1. Solana Program (Smart Contract) - Primary Orchestrator
**Location**: `programs/gpu-cluster/src/lib.rs`

Core on-chain orchestration functionality:
- **Provider Registry**: Store GPU provider accounts with specs (VRAM, compute capability, price per hour)
- **Job Marketplace**: Job postings with requirements (GPU type, duration, budget)
- **Job Matching Engine**: On-chain algorithm to match jobs to available providers
- **Job Assignment**: Assign matched jobs to providers and update state
- **State Management**: Track job lifecycle (Posted → Matched → Assigned → InProgress → Completed/Failed)
- **Escrow System**: Hold client payments until job completion
- **Reputation System**: Track provider performance and client ratings
- **Job Status Updates**: Providers update job status on-chain

**Key accounts:**
- `ProviderAccount`: GPU specs, availability status, reputation score, current job
- `JobAccount`: Requirements, budget, status, assigned provider, timestamps
- `EscrowAccount`: Payment escrow for job execution
- `GlobalState`: System-wide configuration and statistics

**Key instructions:**
- `register_provider`: Register GPU provider with specs
- `update_provider_status`: Mark provider as available/unavailable
- `post_job`: Create new job posting with requirements
- `match_job`: On-chain matching algorithm (can be called by anyone)
- `accept_job`: Provider accepts matched job assignment
- `start_job`: Provider signals job execution started
- `complete_job`: Provider marks job complete, triggers payment release
- `cancel_job`: Client or provider cancels job

### 2. Provider Node Client
**Location**: `provider-node/`

Rust application that:
- Registers provider on-chain via Solana program
- Polls blockchain for assigned jobs (or listens to events)
- Downloads job payload from centralized storage/coordinator
- Executes GPU workloads (PyTorch/TensorFlow containers)
- Updates job status on-chain (start, progress, complete)
- Uploads results to storage
- Manages local GPU resources and availability

### 3. Centralized Coordinator (Minimal)
**Location**: `coordinator/`

Lightweight Node.js/TypeScript service that:
- Provides job payload storage and delivery (not matching)
- Monitors on-chain job state changes
- Serves job payloads to providers when requested
- Stores job results (can use IPFS or centralized storage for v1)
- Optional: Provides WebSocket notifications for job state changes

### 4. Client SDK
**Location**: `client-sdk/`

Rust library for clients to:
- Submit jobs to the marketplace (on-chain)
- Deposit payment to escrow (on-chain)
- Query job status (on-chain)
- Trigger job matching (on-chain)
- Retrieve results from coordinator

### 5. Enterprise-Grade Web Interface
**Location**: `web-ui/`

Modern Next.js 14 App Router application with world-class architecture:

**Architecture Patterns:**
- **Feature-Based Structure**: Domain-driven organization with colocated components, hooks, and utilities
- **Server Components**: Leverage React Server Components for data fetching and SEO
- **Client Components**: Interactive UI with proper client boundaries
- **Type-Safe API Layer**: Generated TypeScript types from Anchor IDL
- **State Management**: TanStack Query (React Query) for server state, Zustand for client state
- **Wallet Integration**: Solana Wallet Adapter with proper provider setup
- **Design System**: Component library with Storybook for isolated development

**Key Features:**
- Provider registration and status dashboard
- Job submission form with validation
- Real-time job status monitoring (blockchain polling/WebSocket)
- Payment history and escrow tracking
- Provider dashboard (view assigned jobs, update status)
- Transaction history and explorer links
- Error boundaries and loading states
- Responsive design with mobile support

## Implementation Steps

### Phase 1: Solana Program - Core Orchestration
1. Set up Anchor workspace with Solana program
2. Define account structures (Provider, Job, Escrow, GlobalState)
3. Implement provider registration and status management
4. Implement job posting with requirements
5. **Implement on-chain job matching algorithm** (first-fit or best-fit)
6. Implement job assignment and acceptance flow
7. Implement job lifecycle state transitions
8. Implement escrow deposit/withdrawal with automatic release
9. Implement reputation tracking

### Phase 2: Provider Node
1. Create Rust binary for provider node
2. Implement Solana wallet integration
3. Implement provider registration flow
4. Implement blockchain polling/listening for job assignments
5. Create job execution engine (Docker container runner)
6. Implement on-chain status updates (start, complete)
7. Implement result upload to coordinator

### Phase 3: Coordinator Service
1. Set up Node.js service with Solana web3.js
2. Implement job payload storage (Google Cloud Storage for v1)
3. Implement result storage
4. Create API endpoints for payload/results retrieval
5. Optional: WebSocket for real-time updates

### Phase 4: Client SDK
1. Create Rust library crate
2. Implement job submission functions (on-chain)
3. Implement payment escrow interactions (on-chain)
4. Implement job matching trigger (on-chain)
5. Add job status querying (on-chain)
6. Add result retrieval from coordinator

### Phase 5: Web Interface - Enterprise Architecture

1. **Project Setup & Configuration**
   - Initialize Next.js 14 with App Router and TypeScript strict mode
   - Configure Tailwind CSS with design system tokens
   - Set up ESLint, Prettier, Husky, and lint-staged
   - Configure environment variables for Solana RPC endpoints
   - Set up TanStack Query with proper caching strategies
   - Initialize Storybook for component development

2. **Core Infrastructure**
   - Create root layout with wallet provider and query client
   - Set up Solana client utilities with connection pooling
   - Generate TypeScript types from Anchor IDL
   - Create feature-based directory structure
   - Set up error boundaries and loading states
   - Configure Cloud Run deployment (Dockerfile, next.config.js)

3. **Design System & UI Components**
   - Build base UI component library (Button, Card, Input, etc.)
   - Create wallet connection components
   - Build layout components (Header, Footer, Navigation)
   - Implement responsive design patterns
   - Set up dark/light theme support (if needed)

4. **Provider Feature Module**
   - Provider registration form with validation
   - Provider status dashboard with real-time updates
   - Provider job management interface
   - Custom hooks for provider operations
   - API functions for on-chain interactions

5. **Job Feature Module**
   - Job submission form with file upload
   - Job status monitoring with polling/WebSocket
   - Job list with filtering and sorting
   - Job matching trigger interface
   - Custom hooks for job operations

6. **Payment Feature Module**
   - Escrow status tracking
   - Payment history display
   - Transaction explorer links
   - Payment confirmation flows

7. **Testing & Quality**
   - Unit tests for utilities and hooks
   - Component tests with Vitest
   - E2E tests for critical flows with Playwright
   - Storybook stories for all components

### Phase 6: Testing & Integration
1. Local validator testing
2. End-to-end job execution flow (all on-chain orchestration)
3. Payment escrow testing
4. Multi-provider scenario testing
5. Job matching algorithm testing

## Technical Stack

**Blockchain & Smart Contracts:**
- **Solana**: Anchor framework v0.30+
- **Rust**: Latest stable with strict clippy lints
- **IDL Generation**: Automatic TypeScript type generation

**Frontend:**
- **Next.js**: 14+ with App Router
- **React**: 18+ with Server Components
- **TypeScript**: 5+ with strict mode
- **Tailwind CSS**: 3+ with JIT compilation
- **TanStack Query**: v5 for server state management
- **Zustand**: Lightweight client state management
- **Solana Web3.js**: Latest version
- **Wallet Adapter**: @solana/wallet-adapter-react + wallets

**Backend Services:**
- **Coordinator**: Node.js 20+ with Express/Fastify
- **TypeScript**: Strict mode throughout

**Development Tools:**
- **ESLint**: Next.js recommended + custom rules
- **Prettier**: Code formatting
- **Husky**: Git hooks for pre-commit checks
- **lint-staged**: Run linters on staged files
- **TypeScript**: Strict type checking
- **Vitest**: Unit and integration testing
- **Playwright**: E2E testing
- **Storybook**: Component development and documentation

**Infrastructure:**
- **Docker**: Containerization for GPU workloads and web app
- **Cloud Run**: Google Cloud Run for web UI deployment (serverless containers)
- **Cloud Storage**: Google Cloud Storage for job payloads and results
- **Cloud Build**: For building Docker images (optional, can use local builds)

## Key Files Structure

```
decentralized_compute_cluster/
├── programs/
│   └── gpu-cluster/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs              # Main Solana program
│           ├── instructions/      # Instruction handlers
│           │   ├── mod.rs
│           │   ├── provider.rs    # Provider registration
│           │   ├── job.rs         # Job posting and management
│           │   └── matching.rs    # Job matching algorithm
│           └── state/             # Account structures
│               ├── mod.rs
│               ├── provider.rs
│               ├── job.rs
│               └── escrow.rs
├── provider-node/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                # Provider node application
│       ├── blockchain.rs          # Solana interactions
│       └── executor.rs            # GPU job execution
├── coordinator/
│   ├── package.json
│   ├── tsconfig.json
│   └── src/
│       ├── index.ts               # Express server
│       ├── storage.ts             # Payload/result storage
│       └── solana.ts              # Blockchain monitoring
├── client-sdk/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs                 # Client SDK library
│       └── types.rs               # Shared types
├── web-ui/
│   ├── package.json
│   ├── tsconfig.json              # Strict TypeScript config
│   ├── next.config.js
│   ├── tailwind.config.ts         # Tailwind CSS config
│   ├── .eslintrc.json             # ESLint with Next.js rules
│   ├── .prettierrc                # Prettier config
│   ├── Dockerfile                 # Dockerfile for Cloud Run deployment
│   ├── cloudbuild.yaml            # Optional Cloud Build config
│   ├── .dockerignore
│   ├── src/
│   │   ├── app/                   # Next.js 14 App Router
│   │   │   ├── layout.tsx         # Root layout with providers
│   │   │   ├── page.tsx           # Home page
│   │   │   ├── (auth)/            # Auth route group
│   │   │   │   └── connect/       # Wallet connection
│   │   │   ├── (dashboard)/       # Dashboard route group
│   │   │   │   ├── provider/      # Provider pages
│   │   │   │   │   ├── page.tsx
│   │   │   │   │   └── jobs/      # Provider job management
│   │   │   │   └── client/        # Client pages
│   │   │   │       ├── page.tsx
│   │   │   │       ├── submit/    # Job submission
│   │   │   │       └── jobs/      # Job monitoring
│   │   │   └── api/               # API routes
│   │   │       └── jobs/          # Job API endpoints
│   │   ├── components/            # Shared components
│   │   │   ├── ui/                # Base UI components
│   │   │   │   ├── button.tsx
│   │   │   │   ├── card.tsx
│   │   │   │   ├── input.tsx
│   │   │   │   ├── select.tsx
│   │   │   │   ├── dialog.tsx
│   │   │   │   └── ...
│   │   │   ├── wallet/            # Wallet components
│   │   │   │   ├── wallet-button.tsx
│   │   │   │   ├── wallet-provider.tsx
│   │   │   │   └── wallet-modal.tsx
│   │   │   └── layout/            # Layout components
│   │   │       ├── header.tsx
│   │   │       ├── footer.tsx
│   │   │       └── navigation.tsx
│   │   ├── features/              # Feature-based modules
│   │   │   ├── provider/          # Provider feature
│   │   │   │   ├── components/   # Feature-specific components
│   │   │   │   │   ├── provider-registration-form.tsx
│   │   │   │   │   ├── provider-status-card.tsx
│   │   │   │   │   └── provider-dashboard.tsx
│   │   │   │   ├── hooks/        # Feature-specific hooks
│   │   │   │   │   ├── use-provider-registration.ts
│   │   │   │   │   ├── use-provider-status.ts
│   │   │   │   │   └── use-provider-jobs.ts
│   │   │   │   ├── api/          # Feature API functions
│   │   │   │   │   └── provider-api.ts
│   │   │   │   └── types.ts      # Feature types
│   │   │   ├── jobs/             # Job feature
│   │   │   │   ├── components/
│   │   │   │   │   ├── job-submission-form.tsx
│   │   │   │   │   ├── job-status-card.tsx
│   │   │   │   │   ├── job-list.tsx
│   │   │   │   │   └── job-details.tsx
│   │   │   │   ├── hooks/
│   │   │   │   │   ├── use-job-submission.ts
│   │   │   │   │   ├── use-job-status.ts
│   │   │   │   │   ├── use-job-matching.ts
│   │   │   │   │   └── use-job-list.ts
│   │   │   │   ├── api/
│   │   │   │   │   └── job-api.ts
│   │   │   │   └── types.ts
│   │   │   └── payments/         # Payment feature
│   │   │       ├── components/
│   │   │       │   ├── escrow-status.tsx
│   │   │       │   └── payment-history.tsx
│   │   │       ├── hooks/
│   │   │       │   ├── use-escrow-status.ts
│   │   │       │   └── use-payment-history.ts
│   │   │       └── api/
│   │   │           └── payment-api.ts
│   │   ├── lib/                   # Shared utilities
│   │   │   ├── solana/            # Solana utilities
│   │   │   │   ├── client.ts      # Solana client setup
│   │   │   │   ├── program.ts     # Program client (generated from IDL)
│   │   │   │   ├── utils.ts       # Solana helpers
│   │   │   │   └── constants.ts   # Solana constants
│   │   │   ├── api/               # API client setup
│   │   │   │   ├── client.ts      # TanStack Query client
│   │   │   │   └── query-keys.ts # Query key factory
│   │   │   ├── constants.ts       # App constants
│   │   │   └── utils.ts           # General utilities
│   │   ├── stores/                # Zustand stores (client state)
│   │   │   ├── ui-store.ts        # UI state management
│   │   │   └── wallet-store.ts    # Wallet state (if needed)
│   │   └── types/                 # Global TypeScript types
│   │       ├── anchor.ts          # Generated Anchor types
│   │       └── index.ts           # Shared types
│   ├── styles/
│   │   └── globals.css            # Global styles
│   └── public/                    # Static assets
│       ├── images/
│       └── icons/
├── .storybook/                    # Storybook config (at root or in web-ui)
│   ├── main.ts
│   └── preview.ts
├── tests/                         # Test files
│   ├── setup.ts                   # Test setup
│   ├── __mocks__/                 # Mock files
│   └── features/                  # Feature tests
├── Anchor.toml                    # Anchor workspace config
├── .gitignore
├── README.md
└── CONTRIBUTING.md
```

## Frontend Architecture Conventions

### TypeScript Configuration
- **Strict Mode**: Enable all strict type checking options
- **Path Aliases**: Use `@/` for `src/` directory imports
- **No Implicit Any**: All types must be explicit
- **Type Generation**: Auto-generate types from Anchor IDL

### Component Organization
- **Feature-Based**: Group by domain/feature, not by file type
- **Colocation**: Keep related files together (component, hook, types, tests)
- **Server vs Client**: Clearly mark `'use client'` boundaries
- **Component Naming**: PascalCase for components, camelCase for utilities

### State Management
- **Server State**: TanStack Query for all blockchain/API data
- **Client State**: Zustand for UI state (modals, theme, etc.)
- **Query Keys**: Use factory pattern for consistent query keys
- **Caching**: Configure appropriate staleTime and cacheTime

### Code Quality
- **ESLint**: Next.js recommended + custom Solana/Web3 rules
- **Prettier**: Consistent code formatting
- **Husky**: Pre-commit hooks for linting and type checking
- **Import Order**: Group imports (external, internal, relative)

### Testing Strategy
- **Unit Tests**: Vitest for utilities, hooks, and pure functions
- **Component Tests**: React Testing Library + Vitest
- **E2E Tests**: Playwright for critical user flows
- **Storybook**: Visual testing and component documentation

### Cloud Run Deployment
- **Dockerfile**: Multi-stage build for optimized image size
- **Environment Variables**: Use Cloud Run secrets management
- **Health Checks**: Implement `/health` endpoint
- **Build Optimization**: Use Next.js standalone output
- **Static Assets**: Serve from Cloud Storage CDN (optional)

## Version 1 Scope & Limitations

**Centralized Architecture:**
- Single coordinator for payload/results storage (not decentralized)
- All orchestration logic on-chain (Solana program)
- Providers and clients interact directly with blockchain
- Coordinator is optional infrastructure (can be replaced later)

**On-Chain Orchestration:**
- Job matching algorithm runs on-chain (anyone can trigger)
- Job assignment and state management fully on-chain
- Payment escrow and release fully on-chain
- Job status updates require on-chain transactions

**Simplifications for v1:**
- First-fit or simple best-fit matching algorithm
- Basic reputation system (success/failure count)
- Manual job verification (provider self-reports completion)
- Local testing on devnet/localnet only
- No advanced scheduling or load balancing
- Single job per provider at a time

## Next Steps

1. Review and approve this plan
2. Set up development environment
3. Begin Phase 1: Solana Program development
4. Iterate on each phase with testing
5. Deploy to Cloud Run for staging/testing
6. Finalize and document for production readiness

