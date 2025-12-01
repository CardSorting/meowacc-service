# Environment Configuration

**Goal**: Configure environment variables, API keys, and credentials for your deployment.

**Time**: 10-15 minutes  
**Prerequisites**: Initial setup complete

---

## Required Configuration

### Core Environment Variables

Create a `.env` file or set environment variables:

```bash
# Solana Configuration
SOLANA_NETWORK=mainnet  # or testnet, devnet
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com

# Platform Configuration
INFERENCE_API_ENDPOINT=https://api.inference.dev
INFERENCE_API_KEY=your_api_key_here

# Wallet Configuration (optional, auto-detected if not set)
WALLET_PATH=~/.inference_api/wallet.json

# Provider Configuration (if running provider node)
PROVIDER_NODE_ID=your_node_id
PROVIDER_GPU_TYPE=A100
```

**Status**: [ ] Environment variables configured

---

### API Keys

#### Get Your API Key

1. Visit the platform dashboard
2. Navigate to "API Keys"
3. Generate a new API key
4. Copy the key to your `.env` file

**Status**: [ ] API key obtained and configured

---

### Solana Network Configuration

Choose your network:

**Mainnet** (Production):
```bash
SOLANA_NETWORK=mainnet
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
```

**Testnet** (Development):
```bash
SOLANA_NETWORK=testnet
SOLANA_RPC_URL=https://api.testnet.solana.com
```

**Devnet** (Testing):
```bash
SOLANA_NETWORK=devnet
SOLANA_RPC_URL=https://api.devnet.solana.com
```

**Status**: [ ] Network configured

---

## Provider Node Configuration

If you're running a provider node:

### GPU Configuration

```bash
# GPU Type
PROVIDER_GPU_TYPE=A100  # Options: A100, A10, RTX_4090

# GPU Count
PROVIDER_GPU_COUNT=1

# Memory Configuration
PROVIDER_MEMORY_GB=80
```

**Status**: [ ] GPU configuration set

---

### Provider Node Registration

```bash
# Node ID (auto-generated or manual)
PROVIDER_NODE_ID=node_abc123

# Node Name
PROVIDER_NODE_NAME=my-gpu-node

# Region
PROVIDER_REGION=us-west-1
```

**Status**: [ ] Provider node registered

---

## Service-Specific Configuration

### ComfyUI Configuration

```bash
# ComfyUI Service
COMFYUI_ENDPOINT=http://localhost:8188
COMFYUI_API_KEY=your_comfyui_key

# Model Storage
COMFYUI_MODEL_PATH=/models
COMFYUI_OUTPUT_PATH=/output
```

**Status**: [ ] ComfyUI configured

---

### AIDreamBees Configuration

```bash
# AIDreamBees Service
AIDREAMBEES_ENDPOINT=http://localhost:8000
AIDREAMBEES_API_KEY=your_aidreambees_key

# Database
AIDREAMBEES_DB_URL=postgresql://user:pass@localhost:5432/aidreambees
```

**Status**: [ ] AIDreamBees configured

---

### Cloud Run Configuration

```bash
# Google Cloud Run
GCP_PROJECT_ID=your-project-id
GCP_REGION=us-west1
GCP_SERVICE_ACCOUNT=service-account@project.iam.gserviceaccount.com

# Cloud Run Service
CLOUDRUN_SERVICE_NAME=inference-service
CLOUDRUN_IMAGE=gcr.io/project/inference:latest
```

**Status**: [ ] Cloud Run configured

---

## Configuration Verification

### Test Configuration

```python
from inference_api import ModelAPI
import os

# Verify environment variables
assert os.getenv("SOLANA_NETWORK"), "SOLANA_NETWORK not set"
assert os.getenv("INFERENCE_API_KEY"), "INFERENCE_API_KEY not set"

# Test API connection
api = ModelAPI()
api.test_connection()  # Should return True
```

**Status**: [ ] Configuration verified

---

## Security Best Practices

### ✅ Do
- Store API keys in environment variables (not in code)
- Use `.env` files with `.gitignore`
- Rotate API keys regularly
- Use separate keys for dev/prod

### ❌ Don't
- Commit API keys to version control
- Share API keys publicly
- Use production keys in development
- Hardcode credentials in code

---

## Configuration Checklist

- [ ] Core environment variables set
- [ ] API key obtained and configured
- [ ] Solana network selected (mainnet/testnet/devnet)
- [ ] Provider node configured (if applicable)
- [ ] Service-specific configs set (ComfyUI, AIDreamBees, etc.)
- [ ] Cloud Run configured (if using)
- [ ] Configuration verified with test script
- [ ] Security best practices followed

---

## Next Steps

After configuration:
1. **[Provider Node Setup](./PROVIDER_NODE_SETUP.md)** - Set up a provider node (if applicable)
2. **[Deploy Functions](../03-deploy/DEPLOY_FUNCTIONS.md)** - Deploy your first function
3. **[Integrate Services](../04-integrate/)** - Integrate external services

---

## Related Documentation

- **[Containerized Services Integration](../../integration/CONTAINERIZED_SERVICES_INTEGRATION.md)** - Service configuration details
- **[Solana-Cloud Run Integration](../../integration/SOLANA_CLOUDRUN_INTEGRATION.md)** - Cloud Run setup

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

