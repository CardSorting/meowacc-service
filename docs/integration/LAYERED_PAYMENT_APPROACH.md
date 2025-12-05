# Layered Payment Approach

**Date**: 2025-01-28  
**Purpose**: Define a layered payment architecture that accommodates different user types, use cases, and payment preferences while maintaining the decentralized core.

---

## Executive Summary

This document outlines a **layered payment approach** that provides multiple payment options organized by user sophistication and use case, while maintaining Solana blockchain as the core decentralized payment infrastructure.

**Core Philosophy**: Start simple, progress to powerful. Provide multiple entry points, unified by a common escrow system.

---

## Architecture Overview

### Three-Layer Payment Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    USER LAYER                                │
│  Different user types with different needs                  │
└────────────┬────────────────────┬───────────────────────────┘
             │                    │
             ▼                    ▼
┌──────────────────────┐  ┌──────────────────────┐
│  LAYER 1             │  │  LAYER 2             │
│  Onboarding Layer    │  │  Standard Layer      │
│  - Fiat Gateway      │  │  - Traditional APIs  │
│  - Easy Entry        │  │  - Crypto Payments   │
│  - Low Friction      │  │  - Escrow Bridge     │
└──────────┬───────────┘  └──────────┬───────────┘
           │                         │
           └───────────┬─────────────┘
                       │
                       ▼
           ┌───────────────────────┐
           │  LAYER 3               │
           │  Core Layer            │
           │  - Solana Escrow       │
           │  - Smart Contracts     │
           │  - Trustless           │
           │  - Decentralized       │
           └───────────────────────┘
```

---

## Layer 1: Onboarding Layer (Entry Point)

### Purpose

Lower the barrier to entry for users new to cryptocurrency and blockchain technology.

### Target Users

- First-time cryptocurrency users
- Users who prefer traditional payment methods
- Users who need immediate access without crypto setup
- Enterprise users requiring compliance and familiar payment flows

### Payment Methods

1. **Fiat Credit Card / Debit Card**
   - Via Stripe or similar payment processor
   - Instant conversion to SOL
   - Seamless user experience

2. **Coinbase Commerce**
   - Multiple cryptocurrency options
   - Familiar crypto payment interface
   - USDC stablecoin support

3. **Bank Transfer / ACH**
   - For larger deposits
   - Lower fees for high-value transactions
   - Manual processing time

4. **PayPal / Apple Pay / Google Pay**
   - One-click payment options
   - Maximum convenience
   - Higher fees accepted

### Features

- ✅ **Zero Crypto Knowledge Required**
- ✅ **Instant Account Creation**
- ✅ **Familiar Payment Methods**
- ✅ **Auto-Conversion to SOL**
- ✅ **Guided Onboarding Flow**

### Implementation

```
User Payment → Payment Processor → Auto-Convert → SOL Deposit → Layer 3 Escrow
```

### Flow Example

1. User selects "Pay with Credit Card"
2. Enters card details via Stripe
3. Payment processed ($100)
4. System converts to SOL automatically
5. SOL deposited to user's account balance
6. User can now use platform

### Limitations

- ⚠️ Higher fees (payment processor + conversion)
- ⚠️ Requires trust in payment processor
- ⚠️ Not fully decentralized
- ⚠️ Limited to deposit/withdrawal use cases

---

## Layer 2: Standard Layer (Bridge Layer)

### Purpose

Provide traditional API-based payment interfaces that bridge to the decentralized core.

### Target Users

- Developers familiar with APIs
- Applications integrating payments
- Users comfortable with cryptocurrency
- Businesses requiring programmatic access

### Payment Methods

1. **REST API Payments**
   - Deposit via API
   - Balance management
   - Transaction history
   - Webhook notifications

2. **Multi-Cryptocurrency Support**
   - BTC, ETH, USDC deposits
   - Auto-conversion to SOL
   - Support for major stablecoins

3. **Custodial Wallet Service**
   - Platform-managed wallets
   - Simplified key management
   - Recovery options

4. **Payment Subscriptions**
   - Recurring payment setup
   - Auto-topup functionality
   - Budget management

### Features

- ✅ **API-First Design**
- ✅ **Multi-Currency Support**
- ✅ **Webhook Integration**
- ✅ **Balance Management**
- ✅ **Transaction History**

### Implementation

```
API Request → Payment Gateway → Currency Conversion → SOL Balance → Layer 3 Escrow
```

### Flow Example

1. Developer calls `POST /api/v1/payments/deposit`
2. Provides BTC address or credit card
3. Payment processed via API
4. Converted to SOL and added to account
5. Balance updated in database
6. Webhook sent to application

### Limitations

- ⚠️ Requires API trust
- ⚠️ Custodial wallet model
- ⚠️ Platform dependency
- ⚠️ Centralized balance management

---

## Layer 3: Core Layer (Decentralized Foundation)

### Purpose

The trustless, decentralized payment infrastructure that powers all layers.

### Target Users

- Advanced users
- DeFi-native users
- Providers (payment recipients)
- Users requiring full decentralization
- High-volume users

### Payment Methods

1. **Direct SOL Transactions**
   - Native Solana blockchain
   - Smart contract escrow
   - Trustless execution

2. **SPL Token Support**
   - USDC on Solana
   - Other SPL tokens
   - Cross-chain bridges

3. **Self-Custody Wallets**
   - Phantom, Solflare, etc.
   - Full wallet control
   - No platform custody

4. **Smart Contract Escrow**
   - Automated payment release
   - Trustless job execution
   - Immutable records

### Features

- ✅ **Fully Decentralized**
- ✅ **Trustless Escrow**
- ✅ **Low Fees** (~$0.00001 per transaction)
- ✅ **Smart Contract Automation**
- ✅ **Immutable Records**
- ✅ **No Platform Dependency**

### Implementation

```
User Wallet → Solana Transaction → Smart Contract Escrow → Job Execution → Auto-Release
```

### Flow Example

1. User connects Phantom wallet
2. Approves SOL deposit to escrow (1 SOL)
3. Transaction confirmed on Solana
4. Job executes with escrow held
5. Upon completion, smart contract releases payment
6. Provider receives SOL automatically

### Limitations

- ⚠️ Requires crypto knowledge
- ⚠️ Wallet setup required
- ⚠️ Network fees (minimal)
- ⚠️ Blockchain complexity

---

## Layer Interaction & Conversion

### Unidirectional Flow

All layers eventually convert to Layer 3 (Solana escrow) for job execution:

```
Layer 1 (Fiat) → Convert to SOL → Layer 3 (Escrow)
Layer 2 (API)  → Convert to SOL → Layer 3 (Escrow)
Layer 3 (Direct) → Direct to Escrow
```

### User Progression Path

```
┌─────────────────────────────────────────────────────────┐
│  New User Journey                                        │
│                                                          │
│  Start: Layer 1 (Onboarding)                            │
│    ↓                                                     │
│  Learn: Layer 2 (Standard)                              │
│    ↓                                                     │
│  Advance: Layer 3 (Core)                                │
│                                                          │
│  Users can stay at any layer or progress naturally      │
└─────────────────────────────────────────────────────────┘
```

### Conversion Mechanisms

1. **Layer 1 → Layer 3**
   - Payment processor receives fiat
   - Auto-converts to SOL via exchange
   - Deposits SOL to user's on-chain account
   - Balance tracked both on-chain and in database

2. **Layer 2 → Layer 3**
   - API accepts multiple currencies
   - Converts to SOL via DEX or exchange
   - Maintains SOL balance on-chain
   - API balance reflects on-chain balance

3. **Layer 3 → Layer 3**
   - Direct blockchain transactions
   - No conversion needed
   - Pure on-chain flow

---

## Unified Escrow System

### Core Principle

**All payments, regardless of entry layer, ultimately flow through Solana smart contract escrow.**

### Escrow Architecture

```
┌─────────────────────────────────────────────────────────────┐
│              Unified Escrow System (Layer 3)                │
│                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │ Layer 1 Funds│  │ Layer 2 Funds│  │ Layer 3 Funds│     │
│  │ (Converted)  │  │ (Converted)  │  │ (Direct)     │     │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘     │
│         │                 │                  │              │
│         └─────────────────┼──────────────────┘              │
│                           │                                 │
│                           ▼                                 │
│              ┌──────────────────────────┐                   │
│              │  Solana Smart Contract   │                   │
│              │  Payment Escrow          │                   │
│              │                          │                   │
│              │  - Holds SOL             │                   │
│              │  - Tracks Jobs           │                   │
│              │  - Auto-releases         │                   │
│              │  - Handles Refunds       │                   │
│              └──────────────────────────┘                   │
└─────────────────────────────────────────────────────────────┘
```

### Escrow Features

- **Single Source of Truth**: All payments use same escrow contract
- **Unified Logic**: Same payment release logic for all layers
- **Cost Tracking**: Unified cost tracking across all payment methods
- **Refund Processing**: Same refund mechanism for all users

---

## User Experience by Layer

### Layer 1: Simplified Experience

**User Story**: "I just want to generate an image without learning about crypto"

```
1. User visits platform
2. Clicks "Get Started"
3. Enters email and password
4. Selects "Pay with Credit Card"
5. Enters card details
6. $10 charged, account funded with SOL
7. User can immediately use platform
8. All complexity hidden
```

**Time to First Use**: 2-3 minutes

### Layer 2: Developer Experience

**User Story**: "I want to integrate payments into my application"

```python
# Developer code example
from inference_api import Client

client = Client(api_key="your_key")

# Deposit via API
client.payments.deposit(
    amount=100,
    currency="USD",
    method="credit_card"
)

# Use balance for jobs
result = client.generate_image(
    model="stable-diffusion",
    prompt="a sunset"
)
```

**Time to Integration**: 15-30 minutes

### Layer 3: Power User Experience

**User Story**: "I want full control and lowest fees"

```python
from inference_api import Client
from solana.rpc.async_api import AsyncClient

# Connect wallet
client = Client(wallet_path="~/.config/solana/id.json")

# Direct SOL deposit to escrow
await client.deposit_to_escrow(
    amount=1.0,  # 1 SOL
    job_id="job_123"
)

# Trustless execution
result = await client.generate_image(
    model="stable-diffusion",
    prompt="a sunset"
)
# Payment automatically released upon completion
```

**Time to Setup**: 10-15 minutes (wallet setup)

---

## Payment Method Comparison

| Feature | Layer 1 (Fiat) | Layer 2 (API) | Layer 3 (Direct) |
|---------|---------------|---------------|------------------|
| **Setup Time** | 2-3 min | 15-30 min | 10-15 min |
| **Fees** | 2.9% + $0.30 | 1-2% | ~$0.00001 |
| **Crypto Knowledge** | None | Basic | Advanced |
| **Decentralization** | Low | Medium | High |
| **Trust Required** | High | Medium | None |
| **User Control** | Low | Medium | High |
| **Best For** | New users | Developers | Power users |

---

## Implementation Architecture

### System Components

```
┌─────────────────────────────────────────────────────────────┐
│                    Payment Gateway Layer                    │
│                                                              │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐           │
│  │ Stripe     │  │ Coinbase   │  │ Bank API   │           │
│  │ Integration│  │ Commerce   │  │ Integration│           │
│  └─────┬──────┘  └─────┬──────┘  └─────┬──────┘           │
│        │               │                │                   │
└────────┼───────────────┼────────────────┼───────────────────┘
         │               │                │
         └───────────────┼────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                   Conversion Service                        │
│                                                              │
│  - Fiat → SOL                                               │
│  - Crypto → SOL                                             │
│  - Rate management                                          │
│  - Exchange integration                                     │
└──────────────────────┬───────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│                   Balance Management                        │
│                                                              │
│  - On-chain balance tracking                                │
│  - Off-chain balance cache                                  │
│  - Balance synchronization                                  │
│  - Multi-currency support                                   │
└──────────────────────┬───────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│              Solana Smart Contract Escrow                   │
│                                                              │
│  - Payment holding                                          │
│  - Job execution tracking                                   │
│  - Automatic payment release                                │
│  - Refund processing                                        │
└─────────────────────────────────────────────────────────────┘
```

### Database Schema (Off-Chain Tracking)

```sql
-- User payment accounts
CREATE TABLE payment_accounts (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL,
    layer_type VARCHAR(20) NOT NULL, -- 'layer1', 'layer2', 'layer3'
    on_chain_address VARCHAR(44), -- Solana address
    balance_sol DECIMAL(18, 9),
    balance_usd DECIMAL(10, 2),
    created_at TIMESTAMP,
    updated_at TIMESTAMP
);

-- Payment transactions
CREATE TABLE payment_transactions (
    id UUID PRIMARY KEY,
    account_id UUID NOT NULL,
    layer_type VARCHAR(20),
    payment_method VARCHAR(50), -- 'credit_card', 'btc', 'sol', etc.
    amount DECIMAL(18, 9),
    amount_sol DECIMAL(18, 9), -- Converted amount
    currency VARCHAR(10),
    status VARCHAR(20), -- 'pending', 'completed', 'failed'
    on_chain_tx_signature VARCHAR(88), -- Solana transaction
    created_at TIMESTAMP
);

-- Conversion rates
CREATE TABLE conversion_rates (
    id UUID PRIMARY KEY,
    from_currency VARCHAR(10),
    to_currency VARCHAR(10),
    rate DECIMAL(18, 9),
    timestamp TIMESTAMP,
    source VARCHAR(50) -- 'coinbase', 'binance', etc.
);
```

---

## Migration Between Layers

### Upward Migration (Layer 1 → 2 → 3)

Users can naturally progress to more advanced layers:

#### Layer 1 → Layer 2
- **Trigger**: User requests API access
- **Process**: Generate API keys, enable programmatic access
- **Migration**: Same account, new capabilities

#### Layer 2 → Layer 3
- **Trigger**: User connects external wallet
- **Process**: Link wallet address, enable direct transactions
- **Migration**: Can use both API and direct wallet

### Downward Compatibility

Users can always fall back to simpler layers:
- Layer 3 users can use Layer 2 APIs
- Layer 2 users can use Layer 1 payment methods
- Full backward compatibility maintained

---

## Cost Structure by Layer

### Layer 1 Costs

- **Payment Processor Fee**: 2.9% + $0.30 (Stripe) or 1% (Coinbase)
- **Conversion Fee**: 0.5-1% (exchange spread)
- **Platform Fee**: Optional small fee for convenience
- **Total**: ~3-4% per transaction

### Layer 2 Costs

- **API Processing Fee**: 1-2% (if applicable)
- **Conversion Fee**: 0.5-1% (exchange spread)
- **Platform Fee**: Optional small fee for API access
- **Total**: ~1.5-3% per transaction

### Layer 3 Costs

- **Network Fee**: ~$0.00001 per transaction
- **No Platform Fee**: Direct blockchain transactions
- **Total**: Minimal (network fees only)

---

## Security Considerations

### Layer 1 Security

- ✅ **PCI Compliance**: Payment processor handles card data
- ✅ **Regulatory Compliance**: Payment processor manages compliance
- ⚠️ **Platform Trust**: Users trust platform with payment processing
- ⚠️ **Data Storage**: Payment data stored with processor

### Layer 2 Security

- ✅ **API Authentication**: Secure API keys
- ✅ **Rate Limiting**: Prevent abuse
- ⚠️ **Centralized Balance**: Platform manages balances
- ⚠️ **API Dependency**: Requires platform availability

### Layer 3 Security

- ✅ **Cryptographic Security**: Blockchain security
- ✅ **Self-Custody**: Users control their keys
- ✅ **No Platform Dependency**: Direct blockchain access
- ⚠️ **User Responsibility**: Users manage wallet security

---

## Use Case Recommendations

### When to Use Layer 1

- ✅ First-time users
- ✅ One-off payments
- ✅ Small amounts (< $50)
- ✅ Enterprise compliance requirements
- ✅ User prefers traditional payment methods

### When to Use Layer 2

- ✅ Application integration
- ✅ Automated payments
- ✅ Subscription services
- ✅ Multi-currency needs
- ✅ Programmatic balance management

### When to Use Layer 3

- ✅ High-volume users
- ✅ Cost-sensitive operations
- ✅ Full decentralization requirement
- ✅ Advanced DeFi users
- ✅ Provider payments (receiving)

---

## Implementation Roadmap

### Phase 1: Core Layer (Months 1-2)

**Priority**: High  
**Goal**: Establish decentralized foundation

- ✅ Solana smart contract escrow
- ✅ Direct SOL payment support
- ✅ Wallet integration
- ✅ Payment release automation

### Phase 2: Standard Layer (Months 2-3)

**Priority**: High  
**Goal**: Enable API-based payments

- ⏳ REST API for payments
- ⏳ Multi-currency deposit API
- ⏳ Balance management API
- ⏳ Webhook system

### Phase 3: Onboarding Layer (Months 3-4)

**Priority**: Medium  
**Goal**: Lower barrier to entry

- ⏳ Stripe integration
- ⏳ Coinbase Commerce integration
- ⏳ Auto-conversion service
- ⏳ Simplified onboarding flow

### Phase 4: Optimization (Months 4-6)

**Priority**: Medium  
**Goal**: Improve user experience

- ⏳ Migration tools between layers
- ⏳ Cost optimization
- ⏳ User education materials
- ⏳ Analytics and monitoring

---

## Success Metrics

### Layer 1 Metrics

- User signup conversion rate
- Time to first payment
- Payment success rate
- User retention after first payment

### Layer 2 Metrics

- API adoption rate
- Developer integration time
- API payment volume
- Webhook delivery success rate

### Layer 3 Metrics

- Direct wallet connections
- On-chain transaction volume
- Cost savings vs other layers
- Provider adoption rate

### Overall Metrics

- Total payment volume by layer
- User progression between layers
- Average fees by layer
- User satisfaction scores

---

## Risk Mitigation

### Layer 1 Risks

**Risk**: Payment processor dependency  
**Mitigation**: Support multiple processors, fallback options

**Risk**: High fees  
**Mitigation**: Clear fee disclosure, offer Layer 3 migration

**Risk**: Regulatory changes  
**Mitigation**: Work with compliant processors, monitor regulations

### Layer 2 Risks

**Risk**: API abuse  
**Mitigation**: Rate limiting, authentication, monitoring

**Risk**: Balance synchronization issues  
**Mitigation**: Real-time sync, reconciliation processes

### Layer 3 Risks

**Risk**: User wallet loss  
**Mitigation**: Education, optional recovery services

**Risk**: Network congestion  
**Mitigation**: Fee optimization, priority transaction options

---

## Conclusion

The layered payment approach provides:

1. **Accessibility**: Layer 1 enables anyone to use the platform
2. **Flexibility**: Layer 2 supports application integration
3. **Decentralization**: Layer 3 maintains trustless core
4. **Progression**: Natural user journey from simple to advanced
5. **Unification**: All layers converge on Solana escrow

This architecture ensures the platform remains **inclusive** while maintaining its **decentralized core**, allowing users to choose their preferred payment method while all payments ultimately benefit from the trustless, low-cost Solana infrastructure.

---

## Next Steps

1. **Design Review**: Review architecture with team
2. **Smart Contract Audit**: Audit Layer 3 escrow contracts
3. **API Design**: Finalize Layer 2 API specifications
4. **Payment Processor Selection**: Choose Layer 1 providers
5. **Prototype Development**: Build proof-of-concept for each layer
6. **User Testing**: Test with different user segments
7. **Documentation**: Create user guides for each layer

---

**Last Updated**: 2025-01-28  
**Status**: Architecture Design - Ready for Implementation Planning

