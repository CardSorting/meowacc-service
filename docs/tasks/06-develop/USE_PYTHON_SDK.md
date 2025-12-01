# Use Python SDK

**Goal**: Use the Python SDK to interact with the platform programmatically.

**Time**: 10 minutes  
**Prerequisites**: Initial setup complete

---

## Quick Start

```python
from inference_api import ModelAPI

api = ModelAPI()
result = api.generate_image("runwayml/stable-diffusion-v1-5", "A sunset")
```

---

## Basic Usage

### Generate Image

```python
from inference_api import ModelAPI

api = ModelAPI()
result = api.generate_image(
    model="runwayml/stable-diffusion-v1-5",
    prompt="A sunset over the ocean",
    width=512,
    height=512
)

result.save("output.png")
```

**Status**: [ ] Image generated

---

### Generate Text

```python
result = api.generate_text(
    model="mistralai/Mistral-7B-Instruct-v0.2",
    prompt="Write a short story about AI"
)

print(result.text)
```

**Status**: [ ] Text generated

---

### Call Deployed Function

```python
result = api.call_function(
    function_name="generate_image",
    prompt="A sunset",
    model="runwayml/stable-diffusion-v1-5"
)
```

**Status**: [ ] Function called

---

## Error Handling

```python
from inference_api.errors import ModelNotFoundError, InferenceError

try:
    result = api.generate_image("invalid-model", "prompt")
except ModelNotFoundError as e:
    print(f"Model not found: {e}")
    print(f"Suggestions: {e.suggestions}")
except InferenceError as e:
    print(f"Inference failed: {e}")
```

**Status**: [ ] Error handling tested

---

## Checklist

- [ ] SDK installed
- [ ] Basic image generation tested
- [ ] Basic text generation tested
- [ ] Function calling tested
- [ ] Error handling tested

---

## Related Documentation

- **[Initial Setup](../01-setup/INITIAL_SETUP.md)** - Setup guide
- **[DX Implementation Plan](../../architecture/DX_IMPLEMENTATION_PLAN.md)** - Implementation details

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

