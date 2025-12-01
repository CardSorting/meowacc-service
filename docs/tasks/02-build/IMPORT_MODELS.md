# Import Models

**Goal**: Import models from HuggingFace and CivitAI for use in your inference functions.

**Time**: 10-20 minutes per model  
**Prerequisites**: Function created

---

## Quick Start

```python
from inference_api.models import import_model

# Import from HuggingFace
model = import_model("runwayml/stable-diffusion-v1-5")

# Import from CivitAI
model = import_model("civitai:12345")
```

---

## Import from HuggingFace

### Basic Import

```python
from inference_api.models import import_model

# Import a model
model = import_model("runwayml/stable-diffusion-v1-5")

# Use in your function
@app.function()
def generate_image(prompt: str):
    result = model.generate(prompt=prompt)
    return result
```

**Status**: [ ] HuggingFace model imported

---

### Specify Model Revision

```python
model = import_model(
    "runwayml/stable-diffusion-v1-5",
    revision="main"  # or specific commit hash
)
```

**Status**: [ ] Model revision specified (if needed)

---

### Import with Metadata

```python
model = import_model(
    "runwayml/stable-diffusion-v1-5",
    include_metadata=True
)

print(model.metadata)
# {
#     "name": "stable-diffusion-v1-5",
#     "author": "runwayml",
#     "type": "image_generation",
#     "framework": "pytorch"
# }
```

**Status**: [ ] Metadata extracted

---

## Import from CivitAI

### Basic Import

```python
# Import by model ID
model = import_model("civitai:12345")

# Or by model name
model = import_model("civitai:animagine-xl")
```

**Status**: [ ] CivitAI model imported

---

### Import Specific Version

```python
model = import_model(
    "civitai:12345",
    version="v2.0"  # Specific version
)
```

**Status**: [ ] Model version specified (if needed)

---

## Automatic Model Resolution

The platform automatically resolves models from multiple sources:

```python
# Try HuggingFace first, then CivitAI
model = import_model("stable-diffusion-v1-5")

# Or specify source explicitly
model = import_model("huggingface:runwayml/stable-diffusion-v1-5")
model = import_model("civitai:12345")
```

**Status**: [ ] Auto-resolution tested

---

## Model Caching

Models are automatically cached after first import:

```python
# First import - downloads and caches
model1 = import_model("runwayml/stable-diffusion-v1-5")

# Second import - uses cache
model2 = import_model("runwayml/stable-diffusion-v1-5")
```

**Status**: [ ] Caching verified

---

## Framework Detection

The platform automatically detects the model framework:

```python
model = import_model("runwayml/stable-diffusion-v1-5")

print(model.framework)  # "pytorch" or "tensorflow"
```

**Status**: [ ] Framework detected

---

## Complete Example

```python
from inference_api import app
from inference_api.models import import_model

# Import model
model = import_model("runwayml/stable-diffusion-v1-5")

@app.function()
def generate_image(prompt: str):
    """Generate image using imported model"""
    # Model is already loaded and cached
    result = model.generate(
        prompt=prompt,
        width=512,
        height=512,
        num_inference_steps=50
    )
    
    return {
        "image": result.image,
        "model": model.id,
        "metadata": model.metadata
    }
```

**Status**: [ ] Complete example created

---

## Model Import Checklist

- [ ] Model source identified (HuggingFace/CivitAI)
- [ ] Model ID/name obtained
- [ ] Model imported successfully
- [ ] Metadata extracted (if needed)
- [ ] Model tested in function
- [ ] Caching verified

---

## Troubleshooting

### Model Not Found
**Problem**: Model ID not found  
**Solution**: 
- Verify model ID/name is correct
- Check if model is public (private models require authentication)
- Try specifying source explicitly: `huggingface:model-id`

### Import Failed
**Problem**: Import process fails  
**Solution**:
- Check internet connection
- Verify model is accessible
- Check model size (very large models may timeout)

### Framework Not Supported
**Problem**: Model framework not detected  
**Solution**:
- Specify framework manually if needed
- Check model documentation for framework requirements

---

## Next Steps

After importing models:
1. **[Build Workflows](./BUILD_WORKFLOWS.md)** - Create complex workflows with multiple models
2. **[Deploy Functions](../03-deploy/DEPLOY_FUNCTIONS.md)** - Deploy functions with imported models
3. **[Use Python SDK](../06-develop/USE_PYTHON_SDK.md)** - Use models via SDK

---

## Related Documentation

- **[Modal Mirror Architecture](../../architecture/MODAL_MIRROR_ARCHITECTURE.md)** - Model integration architecture
- **[Features Overview](../../architecture/FEATURES.md)** - Model import features

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

