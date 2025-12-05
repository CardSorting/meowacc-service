# Container Exposure via Solana - Implementation Roadmap

**Date**: 2025-01-28  
**Purpose**: Roadmap for implementing container exposure using Solana Name Service (SNS) for domain mapping.

---

## Overview

This roadmap outlines the pivot from anonymous inference providing to using **Solana as a container exposure mechanism** with decentralized domain mapping. This enables providers to expose their containers (ComfyUI, AIDreamBees, etc.) to the internet using human-readable `.sol` domains.

---

## Architecture Pivot Summary

### Previous Approach: Anonymous Inference Providing
- Focus: Voluntary compute sharing without payment
- Coordination: Minimal blockchain for job matching
- Exposure: Containers not directly exposed to internet

### New Approach: Solana Container Domain Mapping
- Focus: Expose containers to internet via SNS domains
- Coordination: Solana blockchain for domain-to-container mapping
- Exposure: Direct container access via `.sol` domains

---

## Key Components

### 1. Solana Name Service (SNS) Integration
- **Purpose**: Domain registration and ownership
- **Technology**: SNS protocol on Solana
- **Output**: `.sol` domains owned by providers

### 2. Container Registry Program
- **Purpose**: Map containers to domains on-chain
- **Technology**: Anchor Solana program
- **Output**: On-chain registry of domain → container mappings

### 3. DNS Resolver Service
- **Purpose**: Bridge SNS domains to traditional DNS
- **Technology**: DNS server (trust-dns-server) + Solana queries
- **Output**: DNS resolution for `.sol` domains

### 4. Container Gateway
- **Purpose**: Route HTTP traffic from domains to containers
- **Technology**: HTTP gateway (Axum/Rust)
- **Output**: Request routing to container endpoints

### 5. Provider SDK
- **Purpose**: Easy container registration for providers
- **Technology**: Python SDK
- **Output**: Simple API for providers to register containers

---

## Implementation Phases

### Phase 1: Foundation (Weeks 1-2)
**Goal**: Build core Solana program for container registry

**Tasks**:
- [ ] Create Anchor program `container_domain_registry`
- [ ] Implement SNS domain ownership verification
- [ ] Add container registration instruction
- [ ] Add container update instruction
- [ ] Add heartbeat mechanism
- [ ] Add container deregistration
- [ ] Write unit tests
- [ ] Deploy to devnet

**Deliverables**:
- Solana program deployed
- Program IDL generated
- Test suite passing

---

### Phase 2: DNS Resolution (Weeks 3-4)
**Goal**: Build DNS resolver that queries Solana

**Tasks**:
- [ ] Set up DNS server infrastructure
- [ ] Implement Solana query integration
- [ ] Add DNS caching layer
- [ ] Implement health check integration
- [ ] Add DNS record generation (A records)
- [ ] Performance testing
- [ ] Deploy DNS resolver service

**Deliverables**:
- DNS resolver service running
- Can resolve `.sol` domains to container IPs
- Caching working correctly

---

### Phase 3: HTTP Gateway (Weeks 5-6)
**Goal**: Build HTTP gateway for request routing

**Tasks**:
- [ ] Build HTTP gateway using Axum
- [ ] Implement domain-based routing
- [ ] Add container health checks
- [ ] Implement request forwarding
- [ ] Add connection pooling
- [ ] Add request/response logging
- [ ] Load testing
- [ ] Deploy gateway service

**Deliverables**:
- HTTP gateway service running
- Can route requests to containers
- Health checks working

---

### Phase 4: Provider Integration (Weeks 7-8)
**Goal**: Build SDK and integrate with provider node

**Tasks**:
- [ ] Build Python SDK for container registration
- [ ] Integrate with existing provider node
- [ ] Add automatic heartbeat mechanism
- [ ] Create registration examples
- [ ] Write provider documentation
- [ ] Test end-to-end flow
- [ ] Update provider guide

**Deliverables**:
- Python SDK published
- Provider node integration complete
- Documentation updated

---

### Phase 5: Testing & Production (Weeks 9-10)
**Goal**: End-to-end testing and production deployment

**Tasks**:
- [ ] End-to-end testing
- [ ] Load testing
- [ ] Security audit
- [ ] Performance optimization
- [ ] Monitoring setup
- [ ] Production deployment
- [ ] Documentation finalization

**Deliverables**:
- Production-ready system
- Monitoring dashboard
- Complete documentation

---

## Technical Stack

### Blockchain Layer
- **Solana**: Blockchain for domain registry
- **Anchor**: Solana program framework
- **SNS**: Solana Name Service for domains

### Infrastructure Layer
- **Rust**: DNS resolver and HTTP gateway
- **Python**: Provider SDK
- **Docker**: Container deployment

### Services
- **DNS Resolver**: Custom DNS server
- **HTTP Gateway**: Request routing service
- **Health Checker**: Container health monitoring

---

## Integration Points

### With Existing System

1. **Provider Node Integration**:
   - Provider node registers containers with domains
   - Automatic heartbeat keeps containers active
   - Container status synced with Solana

2. **Coordinator Integration**:
   - Coordinator can query container registry
   - Service discovery via domain lookup
   - Health monitoring integration

3. **Client SDK Integration**:
   - Clients can discover services via domains
   - Direct container access via `.sol` domains
   - No need for coordinator for direct access

---

## Success Metrics

### Technical Metrics
- Domain resolution latency < 100ms
- Container health check success rate > 99%
- DNS cache hit rate > 80%
- Request routing latency < 50ms

### Adoption Metrics
- Number of registered container domains
- Number of active containers
- Request volume per domain
- Provider participation rate

---

## Risks & Mitigations

### Risk 1: DNS Resolution Latency
**Mitigation**: 
- Implement aggressive caching
- Use CDN for DNS responses
- Optimize Solana queries

### Risk 2: Container Availability
**Mitigation**:
- Health checks before routing
- Automatic failover
- Provider reputation system

### Risk 3: SNS Domain Costs
**Mitigation**:
- Document domain registration costs
- Provide cost estimates
- Consider domain sponsorship

### Risk 4: DNS Infrastructure
**Mitigation**:
- Redundant DNS resolvers
- Fallback DNS servers
- Monitor DNS service health

---

## Next Steps

1. **Immediate** (This Week):
   - Review and approve architecture
   - Set up development environment
   - Create project structure

2. **Short-term** (Next 2 Weeks):
   - Start Phase 1 implementation
   - Set up Solana devnet
   - Begin Anchor program development

3. **Medium-term** (Next 2 Months):
   - Complete all implementation phases
   - End-to-end testing
   - Documentation

4. **Long-term** (Next 3+ Months):
   - Production deployment
   - Monitoring and optimization
   - Feature enhancements

---

## Documentation

### For Developers
- [Container Domain Mapping Architecture](./SOLANA_CONTAINER_DOMAIN_MAPPING.md)
- [Implementation Guide](./SOLANA_CONTAINER_DOMAIN_MAPPING.md#implementation-strategy)
- [API Reference](./SOLANA_CONTAINER_DOMAIN_MAPPING.md#provider-registration-flow)

### For Providers
- [Provider Registration Guide](../tasks-provider/REGISTER_CONTAINER_DOMAIN.md) (to be created)
- [Container Exposure Guide](../tasks-provider/EXPOSE_CONTAINER.md) (to be created)

### For Users
- [Accessing Containers via Domains](../docs/USER_GUIDE.md) (to be created)

---

## Questions & Decisions Needed

1. **DNS Infrastructure**:
   - Self-hosted DNS resolver or use existing service?
   - DNS server deployment strategy?

2. **Domain Registration**:
   - Who pays for SNS domain registration?
   - Domain naming conventions?

3. **Container Security**:
   - Authentication/authorization strategy?
   - Rate limiting per domain?

4. **Load Balancing**:
   - Support multiple containers per domain?
   - Load balancing strategy?

---

## Conclusion

This roadmap provides a clear path to implementing container exposure via Solana domains. The architecture leverages Solana's decentralized infrastructure while maintaining compatibility with traditional DNS and HTTP protocols.

**Key Benefits**:
- ✅ Decentralized domain ownership
- ✅ Easy container exposure
- ✅ Dynamic endpoint updates
- ✅ Provider control
- ✅ Human-readable domains

**Next Action**: Begin Phase 1 implementation - Solana program development.

---

**Last Updated**: 2025-01-28  
**Status**: Roadmap - Ready for Implementation

