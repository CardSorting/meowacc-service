# Build Workflows

**Goal**: Create complex multi-step inference workflows.

**Time**: 20-30 minutes  
**Prerequisites**: Functions created, models imported

---

## Overview

Workflows allow you to chain multiple inference steps together for complex AI pipelines.

---

## Basic Workflow

```python
from inference_api import app, workflow

@workflow()
def image_generation_pipeline(prompt: str):
    # Step 1: Generate image
    image = generate_image(prompt)
    
    # Step 2: Upscale image
    upscaled = upscale_image(image)
    
    # Step 3: Add watermark
    final = add_watermark(upscaled)
    
    return final
```

**Status**: [ ] Basic workflow created

---

## Workflow Checklist

- [ ] Workflow steps defined
- [ ] Functions created for each step
- [ ] Workflow tested locally
- [ ] Workflow deployed

---

## Related Documentation

- **[Create Inference Functions](./CREATE_INFERENCE_FUNCTIONS.md)** - Function creation
- **[Import Models](./IMPORT_MODELS.md)** - Model integration

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

