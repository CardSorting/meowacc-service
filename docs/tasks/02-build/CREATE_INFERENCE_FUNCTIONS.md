# Create Inference Functions

**Goal**: Build your first inference function using the `@app.function()` decorator pattern.

**Time**: 15-30 minutes  
**Prerequisites**: Initial setup complete

---

## Quick Start

```python
from inference_api import app

@app.function()
def generate_image(prompt: str, model: str = "runwayml/stable-diffusion-v1-5"):
    """Generate an image from a text prompt"""
    # Your inference logic here
    result = run_inference(model, prompt)
    return result
```

---

## Step-by-Step Guide

### Step 1: Import Required Modules

```python
from inference_api import app
from inference_api.models import load_model
```

**Status**: [ ] Imports added

---

### Step 2: Define Your Function

```python
@app.function(
    gpu="A100",  # Optional: specify GPU type
    memory=16,   # Optional: specify memory in GB
    timeout=300  # Optional: timeout in seconds
)
def my_inference_function(input_data: dict):
    """Your function description"""
    # Function logic here
    return result
```

**Status**: [ ] Function defined

---

### Step 3: Add Inference Logic

```python
@app.function()
def generate_image(prompt: str):
    # Load model
    model = load_model("runwayml/stable-diffusion-v1-5")
    
    # Run inference
    result = model.generate(prompt=prompt)
    
    # Return result
    return {
        "image": result.image,
        "metadata": result.metadata
    }
```

**Status**: [ ] Inference logic added

---

### Step 4: Handle Errors

```python
@app.function()
def generate_image(prompt: str):
    try:
        model = load_model("runwayml/stable-diffusion-v1-5")
        result = model.generate(prompt=prompt)
        return result
    except ModelNotFoundError as e:
        return {"error": f"Model not found: {e}"}
    except InferenceError as e:
        return {"error": f"Inference failed: {e}"}
```

**Status**: [ ] Error handling added

---

## Function Decorator Options

### GPU Selection

```python
@app.function(gpu="A100")  # A100, A10, RTX_4090
def my_function():
    pass
```

**Status**: [ ] GPU specified (if needed)

---

### Memory Configuration

```python
@app.function(memory=32)  # Memory in GB
def my_function():
    pass
```

**Status**: [ ] Memory configured (if needed)

---

### Timeout Configuration

```python
@app.function(timeout=600)  # Timeout in seconds
def my_function():
    pass
```

**Status**: [ ] Timeout configured (if needed)

---

### Async Support

```python
@app.function()
async def my_async_function():
    result = await async_inference()
    return result
```

**Status**: [ ] Async function created (if needed)

---

## Complete Example

```python
from inference_api import app
from inference_api.models import load_model
from inference_api.errors import ModelNotFoundError, InferenceError

@app.function(
    gpu="A100",
    memory=16,
    timeout=300
)
def generate_image(
    prompt: str,
    model: str = "runwayml/stable-diffusion-v1-5",
    width: int = 512,
    height: int = 512
):
    """
    Generate an image from a text prompt.
    
    Args:
        prompt: Text description of the image
        model: Model ID to use
        width: Image width in pixels
        height: Image height in pixels
    
    Returns:
        dict: Image data and metadata
    """
    try:
        # Load model
        model_instance = load_model(model)
        
        # Generate image
        result = model_instance.generate(
            prompt=prompt,
            width=width,
            height=height
        )
        
        return {
            "image": result.image,
            "metadata": {
                "model": model,
                "prompt": prompt,
                "dimensions": f"{width}x{height}",
                "cost": result.cost
            }
        }
    
    except ModelNotFoundError as e:
        return {
            "error": "MODEL_NOT_FOUND",
            "message": f"Model '{model}' not found",
            "suggestions": [
                f"Check spelling: {model}",
                "Try: runwayml/stable-diffusion-v1-5"
            ]
        }
    
    except InferenceError as e:
        return {
            "error": "INFERENCE_ERROR",
            "message": str(e)
        }
```

**Status**: [ ] Complete example created

---

## Testing Your Function

### Local Testing

```python
# Test locally
result = generate_image("A sunset over the ocean")
print(result)
```

**Status**: [ ] Function tested locally

---

### Deploy and Test

```python
# Deploy function
app.deploy()

# Test deployed function
result = app.call("generate_image", prompt="A sunset")
print(result)
```

**Status**: [ ] Function deployed and tested

---

## Function Checklist

- [ ] Function defined with `@app.function()` decorator
- [ ] Inference logic implemented
- [ ] Error handling added
- [ ] GPU/memory/timeout configured (if needed)
- [ ] Function tested locally
- [ ] Function deployed
- [ ] Deployed function tested

---

## Next Steps

After creating your function:
1. **[Import Models](./IMPORT_MODELS.md)** - Learn how to import models from HuggingFace/CivitAI
2. **[Deploy Functions](../03-deploy/DEPLOY_FUNCTIONS.md)** - Deploy your function to the platform
3. **[Build Workflows](./BUILD_WORKFLOWS.md)** - Create complex multi-step workflows

---

## Related Documentation

- **[Modal Mirror Architecture](../../architecture/MODAL_MIRROR_ARCHITECTURE.md)** - Architecture details
- **[DX Implementation Plan](../../architecture/DX_IMPLEMENTATION_PLAN.md)** - Implementation guide

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

