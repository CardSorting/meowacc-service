# Users Path - Generate Images

**Goal**: Generate your first image in 5 minutes.

**Time**: 5-10 minutes  
**Prerequisites**: Python 3.8+, pip

---

## Quick Start

```bash
# Install SDK
pip install inference-api

# Generate an image
python -c "from inference_api import ModelAPI; api = ModelAPI(); api.generate_image('runwayml/stable-diffusion-v1-5', 'a sunset')"
```

**If that worked, you're done!** Check the output directory for your image.

---

## Core Steps (If Quick Start Didn't Work)

### Step 1: Install Python SDK

```bash
# Check Python version
python --version  # Should be 3.8 or higher

# Install SDK
pip install inference-api

# Upgrade if needed
pip install --upgrade inference-api
```

**Verify**: `python -c "import inference_api; print(inference_api.__version__)"` works

---

### Step 2: Generate Your First Image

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

**Verify**: Image file exists in output directory

---

## ✅ Success Checklist

- [ ] Python 3.8+ installed
- [ ] SDK installed (`pip install inference-api`)
- [ ] Can import SDK (`import inference_api`)
- [ ] Generated an image successfully

**If all checked, you're done!** Everything else is optional.

---

## 🚨 If Something Fails

### "pip: command not found"
```bash
python -m ensurepip --upgrade
# OR
python3 -m ensurepip --upgrade
```

### "SDK not found" or "Import error"
```bash
pip install --upgrade inference-api
pip install --user inference-api
```

### "No wallet found"
- The SDK will create one automatically
- Just run your code again
- Wallet will be saved to `~/.inference_api/wallet.json`

### "Connection failed"
- Check internet connection
- Wait 30 seconds and try again (first-time setup can be slow)
- Check if provider nodes are available

### "Model not found"
- Make sure model name is correct
- Check available models: `api.list_models()`
- Wait a few minutes if model needs to be downloaded first

---

## 🎓 Advanced (Optional - Only If You Need It)

Everything below is optional. Only do this if you need it.

### Use Custom Models
```python
api.generate_image(
    model='stabilityai/stable-diffusion-xl-base-1.0',
    prompt='your prompt here',
    num_inference_steps=50
)
```

### Save Results Programmatically
```python
result = api.generate_image('model', 'prompt')
with open('my_image.png', 'wb') as f:
    f.write(result.image_bytes)
```

### Configure Settings
```python
api = ModelAPI(
    wallet_path='custom/path/to/wallet.json',
    output_dir='./output'
)
```

---

## Next Steps

After generating your first image:
1. Try different models
2. Experiment with prompts
3. See full guide: [USE_PYTHON_SDK.md](../../tasks/06-develop/USE_PYTHON_SDK.md)

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Minimal path for users

