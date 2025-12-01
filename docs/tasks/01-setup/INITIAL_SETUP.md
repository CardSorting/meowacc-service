# Initial Setup

**Goal**: Get your environment ready to use the platform in < 5 minutes.

**Time**: 5-10 minutes  
**Prerequisites**: Python 3.8+, pip

---

## Quick Start

```python
from inference_api import ModelAPI

api = ModelAPI()  # Auto-setup on first use
result = api.generate_image("runwayml/stable-diffusion-v1-5", "A sunset")
```

That's it! The first run will automatically:
1. Detect or create a Solana wallet
2. Test connection to the platform
3. Save configuration
4. Make you ready to use the API

---

## Manual Setup Steps

If you prefer manual setup or need more control:

### Step 1: Install the SDK

```bash
pip install inference-api
```

**Status**: [ ] Complete

---

### Step 2: Create or Detect Wallet

The SDK will automatically detect existing Solana wallets in common locations:
- `~/.config/solana/id.json`
- `~/.solana/id.json`

**Auto-detection**:
```python
from inference_api import ModelAPI
api = ModelAPI()  # Automatically detects wallet
```

**Manual wallet creation**:
```python
from inference_api import Wallet

wallet = Wallet.generate()
wallet.save("~/.inference_api/wallet.json")
print(f"Wallet created: {wallet.public_key}")
```

**Status**: [ ] Wallet detected/created

---

### Step 3: Test Connection

The SDK automatically tests the connection on first use:

```python
api = ModelAPI()  # Tests connection automatically
```

**Manual test**:
```python
from inference_api import ModelAPI

api = ModelAPI()
api.test_connection()  # Returns True if connected
```

**Status**: [ ] Connection tested

---

### Step 4: Verify Configuration

Configuration is saved to `~/.inference_api/config.json`:

```python
from inference_api import Config

config = Config.load()
print(f"Wallet: {config.wallet.public_key}")
print(f"API Endpoint: {config.api_endpoint}")
```

**Status**: [ ] Configuration verified

---

## Verification Checklist

- [ ] SDK installed (`pip list | grep inference-api`)
- [ ] Wallet exists (auto-detected or created)
- [ ] Connection test passes
- [ ] Configuration file created at `~/.inference_api/config.json`
- [ ] Can run first inference: `api.generate_image(...)`

---

## Troubleshooting

### Wallet Not Found
**Problem**: No wallet detected  
**Solution**: 
```python
wallet = Wallet.generate()
wallet.save("~/.inference_api/wallet.json")
```

### Connection Failed
**Problem**: Cannot connect to platform  
**Solution**: 
- Check internet connection
- Verify you're using the correct network (mainnet/testnet)
- Check firewall settings

### Configuration Error
**Problem**: Config file not found or invalid  
**Solution**: Delete `~/.inference_api/config.json` and run setup again

---

## Next Steps

After initial setup:
1. **[Environment Configuration](./ENVIRONMENT_CONFIG.md)** - Configure API keys, endpoints
2. **[Create Your First Function](../02-build/CREATE_INFERENCE_FUNCTIONS.md)** - Build your first inference function
3. **[Use Python SDK](../06-develop/USE_PYTHON_SDK.md)** - Learn the SDK basics

---

## Related Documentation

- **[DX Implementation Plan](../../architecture/DX_IMPLEMENTATION_PLAN.md)** - Detailed implementation guide
- **[Hands-Free Developer Experience](../../architecture/HANDS_FREE_DEVELOPER_EXPERIENCE.md)** - Architecture details

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

