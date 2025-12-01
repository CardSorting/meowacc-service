# Testing Workflows

**Goal**: Test inference functions and workflows locally before deployment.

**Time**: 10-15 minutes  
**Prerequisites**: Functions created, local development setup

---

## Testing

### Test Function Locally

```python
from inference_api import app

@app.function()
def generate_image(prompt: str):
    # Your function logic
    return result

# Test locally
result = generate_image("test prompt")
assert result is not None
```

**Status**: [ ] Function tested

---

### Test Workflow

```python
from inference_api import workflow

@workflow()
def my_workflow(input_data):
    # Workflow steps
    return result

# Test workflow
result = my_workflow({"test": "data"})
```

**Status**: [ ] Workflow tested

---

## Checklist

- [ ] Functions tested locally
- [ ] Workflows tested
- [ ] Error cases tested

---

## Related Documentation

- **[Local Development](./LOCAL_DEVELOPMENT.md)** - Development setup

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

