# Integration Documentation

This directory contains integration guides for the decentralized GPU cluster.

---

## ✅ Recommended Integration Approaches

This is a **truly decentralized system** - users interact via SDK or CLI directly with the blockchain. No centralized webapp, no intermediaries.

### 1. SDK Integration (Primary Recommended)

```python
# Install
pip install inference-api

# Use directly in your application
from inference_api import ModelAPI
api = ModelAPI()  # Creates local wallet automatically
result = api.generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a beautiful sunset'
)
result.save('output.png')
```

**Benefits**:
- ✅ Direct blockchain interaction
- ✅ Local wallet management
- ✅ No account creation needed
- ✅ Privacy-preserving
- ✅ Cannot be shut down
- ✅ Integrate into any Python application

**Documentation**: [SDK README](../../sdk/python/README.md)

### 2. CLI Integration (Command-Line)

```bash
# Install
cargo install inference-cli

# Initialize (creates local wallet)
inference-cli init

# Generate
inference-cli generate \
  --model runwayml/stable-diffusion-v1-5 \
  --prompt "a beautiful sunset" \
  --output sunset.png
```

**Benefits**:
- ✅ All SDK features via CLI
- ✅ Easy to use
- ✅ Scriptable
- ✅ No webapp needed
- ✅ Perfect for automation

**Documentation**: [CLI Guide](../CLI_GUIDE.md)

### 3. Local Dashboard (Optional)

```bash
# Start local dashboard
inference-cli dashboard
# Opens browser to http://localhost:8080
```

**Benefits**:
- ✅ Runs on localhost only
- ✅ No external server
- ✅ Privacy-preserving
- ✅ Optional (CLI works without it)
- ✅ Personal monitoring tool

---

## 📚 Integration Documentation

### Core Integration (Recommended)

| Document | Purpose | Status |
|----------|---------|--------|
| **[SDK & CLI Strategy](../SDK_CLI_STRATEGY.md)** | ⭐ Complete decentralized strategy | ✅ Recommended |
| **[CLI Guide](../CLI_GUIDE.md)** | ⭐ CLI reference and examples | ✅ Recommended |
| **[SDK README](../../sdk/python/README.md)** | Python SDK usage guide | ✅ Recommended |

### Service Integration (Optional)

| Document | Purpose | Status |
|----------|---------|--------|
| **[Solana-Cloud Run Integration](./SOLANA_CLOUDRUN_INTEGRATION.md)** | Blockchain and Cloud Run coordination | Optional |
| **[Containerized Services](./CONTAINERIZED_SERVICES_INTEGRATION.md)** | ComfyUI and service integration | Optional |
| **[Dynamic CORS Handling](./DYNAMIC_CORS_HANDLING.md)** | CORS configuration | Optional |

### Payment Integration

| Document | Purpose | Status |
|----------|---------|--------|
| **[Layered Payment Approach](./LAYERED_PAYMENT_APPROACH.md)** | Three-layer payment architecture | Reference |
| **[Coinbase Payment Comparison](./COINBASE_PAYMENT_COMPARISON.md)** | Payment options comparison | Reference |
| **[Coordination-Payment Integration](./COORDINATION_PAYMENT_INTEGRATION.md)** | Payment coordination | Reference |

---

## 🚀 Quick Start Guide

### For Users: Generate Images

**Option 1: Python SDK (Recommended)**
```bash
# Install
pip install inference-api

# Use
python << EOF
from inference_api import ModelAPI
result = ModelAPI().generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a sunset'
)
print(f"Saved to: {result.path}")
EOF
```

**Option 2: CLI**
```bash
# Install
cargo install inference-cli

# Initialize
inference-cli init

# Generate
inference-cli generate --model runwayml/stable-diffusion-v1-5 --prompt "a sunset"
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
inference-cli provider earnings
```

### For Developers: Integrate into Application

```python
# your_app.py
from flask import Flask, request, jsonify
from inference_api import ModelAPI

app = Flask(__name__)
api = ModelAPI()  # Local wallet, direct blockchain connection

@app.route('/generate', methods=['POST'])
def generate():
    prompt = request.json['prompt']
    result = api.generate_image(
        model='runwayml/stable-diffusion-v1-5',
        prompt=prompt
    )
    return jsonify({'image_url': result.path})

# Your app interacts directly with blockchain
# No centralized API needed!
```

---

## 🏗️ Decentralized Architecture

```
Your Computer (SDK/CLI)
    ↓ [Direct connection]
Solana Blockchain (Public)
    ↓ [On-chain matching]
Provider Network (Decentralized)
    ↓ [Execute & store]
IPFS (Decentralized Storage)
    ↓ [Retrieve]
Your Computer (SDK/CLI)
```

**Characteristics**:
- ✅ No central authority
- ✅ Privacy-preserving
- ✅ Cannot be shut down
- ✅ Censorship-resistant
- ✅ Self-sovereign

---

## 💡 Integration Best Practices

### 1. Use SDK/CLI First
- Start with SDK for programmatic access
- Use CLI for command-line operations
- Local dashboard optional for monitoring

### 2. Maintain Decentralization
- Keep wallet management local
- Connect directly to blockchain
- Don't introduce centralized intermediaries
- Use IPFS for storage

### 3. Privacy First
- Don't send user data to centralized servers
- Keep keys local
- Use on-chain registries
- Respect user sovereignty

### 4. Test Locally
- Test SDK locally first
- Verify blockchain connections
- Check IPFS access
- Use testnet (devnet) before mainnet

---

## 🎯 Integration Paths

### Path 1: Simple Integration (Users)
1. Install SDK: `pip install inference-api`
2. Use in your code: `ModelAPI().generate_image(...)`
3. Done! No configuration needed

### Path 2: Command-Line Usage
1. Install CLI: `cargo install inference-cli`
2. Initialize: `inference-cli init`
3. Generate: `inference-cli generate ...`
4. Optional: `inference-cli dashboard`

### Path 3: Application Integration
1. Install SDK in your app
2. Integrate API calls
3. Let SDK handle wallet/blockchain
4. Your app stays decentralized

### Path 4: Provider Node
1. Install CLI
2. Start provider: `inference-cli provider start`
3. Earn SOL automatically
4. Monitor: `inference-cli provider stats`

---

## 🆘 Common Questions

### Q: How do users access the system?
**A:** Through SDK or CLI, installed on their own computers.

```python
# SDK
from inference_api import ModelAPI
result = ModelAPI().generate_image(...)
```

```bash
# CLI
inference-cli generate --prompt "..."
```

### Q: What about non-technical users?
**A:** CLI is simple:
```bash
inference-cli generate --prompt "a sunset"
```

Or provide them a simple desktop app that uses the SDK internally.

### Q: How do I monitor jobs?
**A:**
- CLI: `inference-cli jobs list`
- SDK: `api.get_job_status(job_id)`
- Optional: `inference-cli dashboard` (runs locally)

### Q: Can I build a web interface?
**A:** Yes, but keep it decentralized:
- Build a static site that uses SDK in the browser
- User's wallet stays in browser (client-side)
- No backend server needed
- Maintains decentralization

**Avoid:** Building a centralized webapp that manages users/wallets - that contradicts decentralization.

---

## 📞 Getting Help

### Documentation
- **Implementation**: [SDK & CLI Core Strategy](../SDK_CLI_CORE_STRATEGY.md) - 🎯 **START HERE** for building
- **Strategy**: [SDK & CLI Strategy](../SDK_CLI_STRATEGY.md) - Complete vision and context
- **CLI Reference**: [CLI Guide](../CLI_GUIDE.md)
- **SDK Guide**: [SDK README](../../sdk/python/README.md)
- **Project Flow**: [PROJECT_FLOW.md](../PROJECT_FLOW.md)

### Quick Links
- **For Users**: See "Quick Start" above
- **For Providers**: See "Quick Start" above
- **For Developers**: See "Integration Paths" above

---

## 📁 File Structure

```
docs/integration/
├── README.md (this file)
│
├── Service Integration (Optional)
│   ├── SOLANA_CLOUDRUN_INTEGRATION.md
│   ├── CONTAINERIZED_SERVICES_INTEGRATION.md
│   └── DYNAMIC_CORS_HANDLING.md
│
└── Payment Integration (Reference)
    ├── LAYERED_PAYMENT_APPROACH.md
    ├── COINBASE_PAYMENT_COMPARISON.md
    └── COORDINATION_PAYMENT_INTEGRATION.md
```

---

## 🔄 Recent Updates

### December 4, 2025

✅ **Focused on SDK & CLI Approach**

- Removed legacy centralized webapp documentation
- Streamlined focus on decentralized SDK/CLI usage
- Clear guidance for truly decentralized integration
- Emphasized peer-to-peer architecture

**Philosophy**: Truly decentralized - users interact directly with blockchain via SDK/CLI, no centralized webapp.

---

**Recommended Path**: Use [SDK](../../sdk/python/README.md) or [CLI](../CLI_GUIDE.md) for true decentralization.

**Last Updated**: December 4, 2025  
**Status**: SDK/CLI First - Streamlined  
**Philosophy**: Truly Decentralized - No Centralized Webapp

