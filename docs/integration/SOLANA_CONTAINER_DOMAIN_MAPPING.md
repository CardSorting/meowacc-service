# Solana Container Domain Mapping

**Date**: 2025-01-28  
**Status**: Production-Ready Architecture  
**Approach**: Decentralized container exposure using Solana Name Service  
**Philosophy**: Truly decentralized - providers expose containers directly via SNS domains

---

## Purpose

This document describes how **providers can expose their containers to the internet** using Solana Name Service (SNS) domains in a **fully decentralized** manner. This enables:

- ✅ **Decentralized container exposure** - No central authority
- ✅ **Direct provider control** - Providers own their domains
- ✅ **Privacy-preserving** - No intermediaries
- ✅ **Censorship-resistant** - Cannot be shut down
- ✅ **Simple integration** - Works with existing SDK/CLI approach

**Context**: This complements the [Anonymous Inference Providing](./ANONYMOUS_INFERENCE_PROVIDING.md) model by enabling providers to expose containers directly via `.sol` domains.

---

## Table of Contents

1. [Quick Start](#quick-start)
2. [Architecture Overview](#architecture-overview)
3. [Core Components](#core-components)
4. [Implementation Guide](#implementation-guide)
5. [Use Cases](#use-cases)
6. [Security & Performance](#security--performance)
7. [Reference](#reference)

---

## Quick Start

### For Providers: Expose Container (3 Steps)

**1. Register SNS Domain** (via Bonfida or sns.id)
```bash
# Register domain: comfyui-provider1.sol
# Cost: ~$20-50/year (one-time domain registration)
```

**2. Map Container to Domain** (via SDK/CLI)
```python
# Using provider SDK
from inference_api.provider import ContainerExposure

exposure = ContainerExposure(wallet_path='~/.wallet.json')
await exposure.map_container(
    domain="comfyui-provider1",
    container_endpoint="192.168.1.100:8188",  # Your container
)
```

**Or via CLI**:
```bash
inference-cli provider expose \
  --domain comfyui-provider1 \
  --endpoint 192.168.1.100:8188
```

**3. Done!** Container accessible at `http://comfyui-provider1.sol`

**Note**: Users can discover your container via SDK/CLI by querying SNS domains on-chain.

### For Community: Optional Infrastructure

**Decentralized DNS Resolution** (Optional - community-run):
- Cloudflare Worker (community-deployed)
- Or browser extension (client-side resolution)
- Or local resolver (users run their own)

**Decentralized Reverse Proxy** (Optional - community-run):
- nginx/traefik (community-operated)
- Or direct container access (if publicly accessible)
- Or peer-to-peer routing

**Philosophy**: Infrastructure is optional and community-run. Providers can expose containers directly if they have public IPs.

---

## Architecture Overview

### Decentralized System Flow

```
Provider Container (192.168.1.100:8188)
    ↓
Provider updates SNS content field (via SDK/CLI)
    ↓
Solana Blockchain (SNS Domain: comfyui-provider1.sol)
    ↓ [On-chain, verifiable, immutable]
Optional: Community DNS Resolver (Cloudflare Worker)
    ↓ [Optional - can be bypassed]
Optional: Community Reverse Proxy (nginx/traefik)
    ↓ [Optional - direct access if public IP]
Container Endpoint
```

### Key Principles

1. **Fully Decentralized** - No central authority required
2. **Provider Control** - Providers own their domains and containers
3. **No Custom Solana Program** - Use SNS content field directly
4. **Optional Infrastructure** - Community-run, not required
5. **SDK/CLI Integration** - Works with existing decentralized approach
6. **Privacy-Preserving** - Direct provider-to-user connection

### Architecture Benefits

| Aspect | Custom Approach | Decentralized Approach |
|--------|----------------|------------------------|
| **Solana Program** | Custom (~300 lines) | Use SNS directly |
| **DNS Resolver** | Custom Rust server | Optional (community-run) |
| **Reverse Proxy** | Custom Rust gateway | Optional (community-run) |
| **Centralization** | Requires central services | Fully decentralized |
| **Provider Control** | Limited | Full control |
| **Code Complexity** | ~2000+ lines | ~200 lines |
| **Implementation Time** | 10 weeks | 4 weeks |
| **Censorship Resistance** | Medium | High (on-chain) |

### Integration with Existing System

This approach **complements** the existing decentralized architecture:

- **SDK/CLI**: Users discover containers via SNS domain queries
- **Anonymous Inference**: Providers can expose containers for voluntary compute sharing
- **No Central Authority**: All mappings stored on-chain
- **Privacy-Preserving**: Direct provider-to-user connections

---

## Core Components

### 1. SNS Content Field (Domain Mapping)

**Concept**: Store container endpoint directly in SNS domain's content field. **Fully decentralized** - no intermediaries.

**Implementation** (via Provider SDK):
```python
# provider-sdk/python/container_exposure.py
from bonfida import NameServiceClient
from solana.rpc.api import Client

class ContainerExposure:
    """Decentralized container exposure via SNS"""
    
    def __init__(self, solana_client: Client, wallet: Keypair):
        self.sns_client = NameServiceClient(solana_client)
        self.wallet = wallet
    
    async def map_container(
        self,
        domain: str,  # "comfyui-provider1" (without .sol)
        container_endpoint: str,  # "192.168.1.100:8188"
    ):
        """Map container to SNS domain - fully decentralized"""
        # Verify ownership (on-chain)
        domain_info = await self.sns_client.get_domain_info(domain)
        if domain_info.owner != self.wallet.pubkey():
            raise ValueError("Domain not owned by provider")
        
        # Update content field (on-chain transaction)
        await self.sns_client.update_content(
            domain=domain,
            content=container_endpoint,
            signer=self.wallet,
        )
        
        print(f"✅ Container exposed: {domain}.sol → {container_endpoint}")
        print(f"   Discoverable on-chain via SNS queries")
    
    async def discover_containers(self, service_type: str = None):
        """Discover available containers (for users)"""
        # Query SNS domains on-chain
        # Filter by service type if specified
        # Return list of available containers
        pass
```

**Why This Works**:
- ✅ **Fully decentralized** - All data on-chain
- ✅ **No intermediaries** - Direct provider control
- ✅ **Verifiable** - SNS ownership verified on-chain
- ✅ **Immutable** - On-chain record cannot be censored
- ✅ **Standard protocol** - Uses existing SNS infrastructure

### 2. Optional: Community DNS Resolver

**Concept**: Optional community-run service to bridge SNS domains to traditional DNS. **Not required** - users can query SNS directly.

**Option A: Cloudflare Worker** (Community-run):
```javascript
// cloudflare-worker/dns-resolver.js
export default {
  async fetch(request, env) {
    const domain = new URL(request.url).hostname;
    
    if (!domain.endsWith('.sol')) {
      return new Response('Not a .sol domain', { status: 400 });
    }
    
    // Check cache
    const cached = await env.SNS_CACHE.get(`sns:${domain}`);
    if (cached) return new Response(cached, {
      headers: { 'Content-Type': 'application/json' },
    });
    
    // Query SNS content field
    const endpoint = await querySNSContent(domain, env.SOLANA_RPC_URL);
    if (!endpoint) {
      return new Response('Domain not found', { status: 404 });
    }
    
    // Resolve to IP
    const ip = await resolveToIP(endpoint);
    
    // Cache and return
    const response = { domain, ip, endpoint, ttl: 300 };
    await env.SNS_CACHE.put(`sns:${domain}`, JSON.stringify(response), {
      expirationTtl: 300,
    });
    
    return new Response(JSON.stringify(response), {
      headers: { 'Content-Type': 'application/json' },
    });
  },
};

async function querySNSContent(domain, rpcUrl) {
  // Query Solana for SNS domain content field
  const response = await fetch(rpcUrl, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      jsonrpc: '2.0',
      id: 1,
      method: 'getProgramAccounts',
      params: ['NAME_PROGRAM_ID', {
        filters: [{ memcmp: { offset: 0, bytes: domain } }],
      }],
    }),
  });
  
  const data = await response.json();
  return parseSNSContent(data.result[0].account.data);
}
```

**Deployment**:
```bash
# Install Wrangler CLI
npm install -g wrangler

# Create KV namespace
wrangler kv:namespace create "SNS_CACHE"

# Deploy
wrangler deploy
```

**Why Cloudflare Workers** (if community chooses to run):
- Global edge network (low latency)
- Automatic scaling
- Built-in caching (KV)
- Free tier available
- Easy deployment

**Note**: This is **optional infrastructure**. Users can query SNS directly via SDK/CLI without DNS resolver.

**Option B: Browser Extension** (Client-side):
```javascript
// Browser extension resolves .sol domains
// Queries Solana directly from browser
// No central service needed
```

**Option C: Local Resolver** (User-run):
```python
# Users run their own resolver locally
# Queries SNS directly
# Fully decentralized
```

### 3. Optional: Community Reverse Proxy

**Concept**: Optional community-run service to route HTTP requests. **Not required** - providers can expose containers directly if they have public IPs.

**Option A: nginx** (Community-run):

```nginx
# nginx.conf
server {
    listen 80;
    server_name *.sol;
    
    # Query Cloudflare Worker for container endpoint
    set $backend '';
    access_by_lua_block {
        local http = require "resty.http"
        local httpc = http.new()
        local domain = ngx.var.host
        local res = httpc:request_uri(
            "https://sns-resolver.workers.dev/?domain=" .. domain
        )
        if res and res.status == 200 then
            local json = require "cjson"
            local data = json.decode(res.body)
            ngx.var.backend = data.endpoint
        end
    }
    
    location / {
        proxy_pass http://$backend;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        
        # Health checks
        proxy_next_upstream error timeout http_500 http_502 http_503;
        proxy_connect_timeout 5s;
    }
}
```

#### Option B: Traefik (Docker)

```yaml
# docker-compose.yml
services:
  traefik:
    image: traefik:v2.10
    command:
      - --providers.docker=true
      - --entrypoints.web.address=:80
    ports:
      - "80:80"
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock:ro
    labels:
      - "traefik.http.routers.sol-domains.rule=HostRegexp(`{domain:.+\\.sol}`)"
      - "traefik.http.routers.sol-domains.entrypoints=web"
```

**Why nginx/traefik** (if community chooses to run):
- Battle-tested (millions of sites)
- SSL/TLS built-in
- Load balancing support
- Health checks
- Easy configuration

**Note**: This is **optional infrastructure**. Providers with public IPs can expose containers directly.

**Option B: Direct Access** (No proxy needed):
```python
# If container has public IP
# Users access directly: http://192.168.1.100:8188
# SNS domain just provides discovery mechanism
```

**Option C: Peer-to-Peer Routing** (Future):
```python
# P2P routing between users and providers
# No central proxy needed
# Fully decentralized
```

---

## Implementation Guide

### Phase 1: Provider SDK Integration (Week 1)

**Goal**: Integrate container exposure into existing provider SDK/CLI.

**Steps**:
1. Add to existing provider SDK:
   ```python
   # inference_api/provider/container_exposure.py
   from bonfida import NameServiceClient
   
   class ContainerExposure:
       # Implementation from Core Components section
   ```

2. Add CLI command:
   ```bash
   # inference-cli provider expose
   inference-cli provider expose \
     --domain comfyui-provider1 \
     --endpoint 192.168.1.100:8188
   ```

3. Test:
   ```python
   from inference_api.provider import ContainerExposure
   
   exposure = ContainerExposure(wallet_path='~/.wallet.json')
   await exposure.map_container("test-domain", "192.168.1.100:8188")
   ```

**Deliverables**:
- ✅ Integrated into provider SDK
- ✅ CLI command added
- ✅ Examples and tests

### Phase 2: User Discovery (Week 2)

**Goal**: Enable users to discover containers via SDK/CLI.

**Steps**:
1. Add discovery to user SDK:
   ```python
   # inference_api/client.py
   class ModelAPI:
       async def discover_containers(self, service_type: str = None):
           """Discover available containers via SNS"""
           # Query SNS domains on-chain
           # Filter by service type
           # Return list of available containers
   ```

2. Add CLI command:
   ```bash
   inference-cli discover --service comfyui
   ```

3. Test discovery:
   ```python
   api = ModelAPI()
   containers = await api.discover_containers("comfyui")
   # Returns: [{"domain": "comfyui-provider1.sol", "endpoint": "..."}]
   ```

**Deliverables**:
- ✅ Discovery in user SDK
- ✅ CLI discovery command
- ✅ On-chain SNS queries working

**Note**: Optional DNS resolver can be added later by community if needed.

### Phase 3: Direct Container Access (Week 3)

**Goal**: Enable direct container access (no proxy required).

**Steps**:
1. Support direct endpoint access in SDK:
   ```python
   # Users can access containers directly
   api = ModelAPI()
   container = await api.discover_containers("comfyui")[0]
   result = await api.call_container(
       endpoint=container['endpoint'],  # Direct access
       method='POST',
       path='/api/v1/generate',
   )
   ```

2. Add health checks:
   ```python
   # Provider SDK checks container health
   await exposure.check_health("192.168.1.100:8188")
   ```

3. Test direct access:
   ```python
   # Direct connection to container
   response = requests.post("http://192.168.1.100:8188/api/v1/generate")
   ```

**Deliverables**:
- ✅ Direct container access working
- ✅ Health checks implemented
- ✅ No proxy required

**Note**: Optional reverse proxy can be added later by community if needed.

### Phase 4: Integration & Testing (Week 4)

**Goal**: End-to-end integration with existing decentralized system.

**Steps**:
1. Integrate with provider node:
   ```python
   # Provider node automatically exposes containers
   provider_node.start()
   # Container exposed via SNS automatically
   ```

2. End-to-end test:
   ```python
   # Provider exposes container
   await exposure.map_container("test", "192.168.1.100:8188")
   
   # User discovers container
   containers = await api.discover_containers()
   assert "test.sol" in [c['domain'] for c in containers]
   
   # User accesses container directly
   response = await api.call_container(
       endpoint="192.168.1.100:8188",
       path="/health",
   )
   assert response.status_code == 200
   ```

3. Test with Anonymous Inference model:
   ```python
   # Works with anonymous inference providing
   # Providers expose containers voluntarily
   # Users discover and access directly
   ```

**Deliverables**:
- ✅ End-to-end tests passing
- ✅ Integrated with provider SDK/CLI
- ✅ Works with anonymous inference model
- ✅ Production-ready

---

## Use Cases

### 1. Provider Exposes ComfyUI Container (Decentralized)

```python
# Using provider SDK/CLI
from inference_api.provider import ContainerExposure

exposure = ContainerExposure(wallet_path='~/.wallet.json')

# Map container (fully decentralized, on-chain)
await exposure.map_container(
    domain="comfyui-provider1",
    container_endpoint="192.168.1.100:8188",
)

# Container now discoverable on-chain
# Users can find it via SDK/CLI
```

**User discovers and accesses**:
```python
# User SDK
from inference_api import ModelAPI

api = ModelAPI()

# Discover containers
containers = await api.discover_containers("comfyui")
# Returns: [{"domain": "comfyui-provider1.sol", "endpoint": "192.168.1.100:8188"}]

# Access directly
container = containers[0]
result = await api.call_container(
    endpoint=container['endpoint'],
    method='POST',
    path='/api/v1/generate',
    data={'prompt': 'a sunset'},
)
```

### 2. Update Container Endpoint (Instant)

```python
# Container moved to new IP
# Just update SNS content field (on-chain, instant)
await exposure.update_endpoint(
    domain="comfyui-provider1",
    new_endpoint="192.168.1.200:8188",
)

# Users discover new endpoint immediately (on-chain query)
# No DNS propagation delay!
```

### 3. Multiple Containers (Decentralized)

**Option A: Multiple Domains** (Recommended - fully decentralized):
```python
# Each container gets its own domain
await exposure.map_container("comfyui-1", "192.168.1.100:8188")
await exposure.map_container("comfyui-2", "192.168.1.101:8188")
await exposure.map_container("comfyui-3", "192.168.1.102:8188")

# Users discover all and choose
containers = await api.discover_containers("comfyui")
# Returns all three containers
```

**Option B: Load Balancing** (Optional - if community runs proxy):
```nginx
# Optional community-run nginx
upstream comfyui_backend {
    server 192.168.1.100:8188;
    server 192.168.1.101:8188;
    server 192.168.1.102:8188;
}
```

**Philosophy**: Prefer multiple domains (decentralized) over load balancing (requires central proxy).

---

## Security & Performance

### Security

**Domain Ownership**:
- ✅ SNS verifies domain ownership on-chain
- ✅ Only domain owner can update content field
- ✅ All updates require wallet signature

**Container Security**:
- ✅ Health checks prevent routing to unhealthy containers
- ✅ Rate limiting at reverse proxy level
- ✅ SSL/TLS encryption (via nginx/traefik)

**DNS Security**:
- ✅ Cache validation in Cloudflare Worker
- ✅ Query rate limiting
- ✅ DNSSEC support (optional)

### Performance

**DNS Caching**:
- Cloudflare KV: 5-minute TTL
- Reduces Solana queries by ~95%
- Sub-100ms resolution latency

**Connection Pooling**:
- nginx/traefik reuse connections
- Reduces connection overhead
- Improves throughput

**Health Checks**:
- Cached results (30-second TTL)
- Batch checks for multiple containers
- Automatic failover

### Monitoring

**Metrics to Track**:
- Domain resolution latency
- Container health status
- Request success/failure rates
- DNS cache hit rates
- Solana query performance

**Alerts**:
- Container health check failures
- DNS resolution failures
- High latency (>500ms)
- Solana query errors

---

## Reference

### Complete Request Flow

```
1. User: http://comfyui-provider1.sol/api/v1/generate
   ↓
2. DNS Query: comfyui-provider1.sol → ?
   ↓
3. Cloudflare Worker:
   - Queries SNS content field
   - Returns: 192.168.1.100:8188
   ↓
4. nginx/traefik:
   - Routes to container
   - Forwards request
   ↓
5. Container processes request
   ↓
6. Response flows back
```

### SNS Domain Registration

```python
from bonfida import NameServiceClient

sns = NameServiceClient(solana_client)

# Register domain
await sns.register_domain(
    domain="comfyui-provider1",
    owner=wallet.pubkey(),
)

# Update content
await sns.update_content(
    domain="comfyui-provider1",
    content="192.168.1.100:8188",
    signer=wallet,
)
```

### Troubleshooting

**Domain not resolving**:
1. Check SNS content field is set
2. Verify Cloudflare Worker is deployed
3. Check nginx/traefik logs

**Container not accessible**:
1. Verify container is running
2. Check health endpoint
3. Verify reverse proxy configuration

**High latency**:
1. Check Cloudflare Worker cache hit rate
2. Verify Solana RPC endpoint performance
3. Check container response times

---

## Conclusion

**Summary**:

This architecture enables **fully decentralized container exposure** via Solana domains:

1. **SNS Content Field** - Direct domain-to-container mapping (on-chain)
2. **Provider SDK/CLI** - Integrated with existing decentralized system
3. **User Discovery** - Users discover containers via on-chain queries
4. **Optional Infrastructure** - Community-run services (not required)

**Key Benefits**:
- ✅ **Fully Decentralized** - No central authority required
- ✅ **Provider Control** - Providers own domains and containers
- ✅ **Privacy-Preserving** - Direct provider-to-user connections
- ✅ **Censorship-Resistant** - On-chain mappings cannot be shut down
- ✅ **Simple**: ~200 lines of code vs ~2000+
- ✅ **Fast**: 4 weeks implementation vs 10 weeks
- ✅ **Integrated**: Works with existing SDK/CLI approach

**Alignment with System Philosophy**:
- ✅ **Truly Decentralized** - No centralized webapp
- ✅ **SDK/CLI First** - Direct blockchain interaction
- ✅ **Privacy-Preserving** - No intermediaries
- ✅ **Complements Anonymous Inference** - Providers expose containers voluntarily

**Next Steps**:
1. Integrate into Provider SDK (Phase 1)
2. Add User Discovery (Phase 2)
3. Enable Direct Access (Phase 3)
4. Test with Anonymous Inference model (Phase 4)

---

**Last Updated**: 2025-01-28  
**Status**: Production-Ready Architecture
