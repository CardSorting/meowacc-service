# Inference API - Python SDK

Python SDK for the Decentralized GPU Compute Cluster. Submit AI inference jobs and get results without managing infrastructure.

## Installation

```bash
pip install inference-api
```

## Quick Start

```python
from inference_api import ModelAPI

# Initialize API (creates wallet automatically if needed)
api = ModelAPI()

# Generate an image
result = api.generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a beautiful sunset over mountains'
)

print(f"Image saved to: {result.path}")
```

## Features

- **Simple API**: Just call `generate_image()` and get your result
- **Automatic Wallet Management**: Wallet created automatically on first use
- **Secure Payments**: Escrow-based payments on Solana blockchain
- **Queue Options**: Priority, Standard, or Batch processing
- **Multiple Models**: Support for various AI models

## Usage Examples

### Basic Image Generation

```python
from inference_api import ModelAPI

api = ModelAPI()

result = api.generate_image(
    model='runwayml/stable-diffusion-v1-5',
    prompt='a cat wearing a space suit'
)

# Access the image
result.image.show()  # Display image
result.save('/path/to/output.png')  # Save to specific path
```

### Advanced Options

```python
result = api.generate_image(
    model='stabilityai/stable-diffusion-xl-base-1.0',
    prompt='a futuristic city at night',
    negative_prompt='blurry, low quality',
    num_inference_steps=50,
    guidance_scale=7.5,
    width=1024,
    height=1024,
    queue_type='priority',  # Get results faster (2x cost)
)
```

### Check Job Status

```python
job_id = "..."  # From previous submission
status = api.get_job_status(job_id)
print(status)
```

### Cancel a Job

```python
api.cancel_job(job_id)  # Only works if not yet assigned
```

### Check Wallet Balance

```python
print(f"Wallet: {api.wallet_address}")
print(f"Balance: {api.get_balance()} SOL")
```

## Configuration

### Environment Variables

```bash
# Coordinator URL (default: http://localhost:3000)
export COORDINATOR_URL="https://coordinator.gpucluster.io"

# Solana RPC URL (default: https://api.devnet.solana.com)
export SOLANA_RPC_URL="https://api.mainnet-beta.solana.com"
```

### Custom Configuration

```python
api = ModelAPI(
    coordinator_url="https://coordinator.gpucluster.io",
    solana_rpc_url="https://api.mainnet-beta.solana.com",
    wallet_path="/path/to/wallet.json",
    output_dir="./my_images"
)
```

## Queue Types

### Priority Queue (Express)
- **Cost**: 2x standard rate
- **Wait Time**: < 30 seconds
- **Use Case**: Real-time applications, urgent requests

```python
result = api.generate_image(..., queue_type='priority')
```

### Standard Queue (Normal)
- **Cost**: Standard rate (1x)
- **Wait Time**: < 2 minutes
- **Use Case**: Most use cases

```python
result = api.generate_image(..., queue_type='standard')
```

### Batch Queue (Economy)
- **Cost**: 0.5x standard rate
- **Wait Time**: Best effort (5-30 minutes)
- **Use Case**: Bulk processing, non-urgent tasks

```python
result = api.generate_image(..., queue_type='batch')
```

## Wallet Management

The SDK automatically creates a Solana wallet on first use and saves it to `~/.inference_api/wallet.json`.

### Fund Your Wallet

For Devnet (testing):
```bash
# Get your wallet address
python -c "from inference_api import ModelAPI; print(ModelAPI().wallet_address)"

# Visit https://faucet.solana.com/ and request airdrop
```

For Mainnet (production):
- Transfer SOL to your wallet address
- Each job costs approximately 0.001-0.01 SOL depending on complexity

### Export Wallet

```python
from inference_api.wallet import WalletManager

wallet_mgr = WalletManager()
public_key = wallet_mgr.export_public_key()
print(f"Public Key: {public_key}")
```

## Error Handling

```python
from inference_api import ModelAPI, JobTimeoutError, PaymentError

api = ModelAPI()

try:
    result = api.generate_image(
        model='runwayml/stable-diffusion-v1-5',
        prompt='a sunset'
    )
except JobTimeoutError:
    print("Job timed out")
except PaymentError:
    print("Payment failed - check wallet balance")
except Exception as e:
    print(f"Error: {e}")
```

## Development

### Install from Source

```bash
git clone https://github.com/gpucluster/sdk-python
cd sdk-python
pip install -e ".[dev]"
```

### Run Tests

```bash
pytest
```

## Support

- Documentation: https://docs.gpucluster.io
- Issues: https://github.com/gpucluster/sdk-python/issues
- Discord: https://discord.gg/gpucluster

## License

MIT License - see LICENSE file for details

