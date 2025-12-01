# Deploy Functions

**Goal**: Deploy your inference functions to the platform for production use.

**Time**: 10-15 minutes  
**Prerequisites**: Function created and tested locally

---

## Quick Start

```python
from inference_api import app

@app.function()
def generate_image(prompt: str):
    # Your function logic
    return result

# Deploy
app.deploy()
```

---

## Step-by-Step Deployment

### Step 1: Verify Function is Ready

```python
# Test function locally first
result = generate_image("test prompt")
assert result is not None
```

**Status**: [ ] Function tested locally

---

### Step 2: Deploy Function

```python
from inference_api import app

# Deploy all functions
app.deploy()

# Or deploy specific function
app.deploy("generate_image")
```

**Status**: [ ] Function deployed

---

### Step 3: Verify Deployment

```python
# Check deployment status
status = app.get_deployment_status("generate_image")
print(status)  # {"status": "deployed", "endpoint": "https://..."}

# Test deployed function
result = app.call("generate_image", prompt="A sunset")
print(result)
```

**Status**: [ ] Deployment verified

---

## Deployment Options

### Basic Deployment

```python
app.deploy()  # Deploy with defaults
```

**Status**: [ ] Basic deployment complete

---

### Deployment with Configuration

```python
app.deploy(
    function="generate_image",
    gpu="A100",
    memory=16,
    timeout=300,
    region="us-west-1"
)
```

**Status**: [ ] Configured deployment complete

---

### Deployment with Environment Variables

```python
app.deploy(
    function="generate_image",
    env={
        "MODEL_CACHE_PATH": "/models",
        "OUTPUT_PATH": "/output"
    }
)
```

**Status**: [ ] Environment variables configured

---

## Deployment Status

### Check Deployment Status

```python
status = app.get_deployment_status("generate_image")
print(status)
# {
#     "status": "deployed",
#     "endpoint": "https://api.inference.dev/functions/generate_image",
#     "version": "v1.0.0",
#     "deployed_at": "2025-01-28T10:00:00Z"
# }
```

**Status**: [ ] Status checked

---

### List Deployed Functions

```python
functions = app.list_deployments()
for func in functions:
    print(f"{func.name}: {func.status}")
```

**Status**: [ ] Deployments listed

---

## Calling Deployed Functions

### Via SDK

```python
from inference_api import ModelAPI

api = ModelAPI()
result = api.call_function("generate_image", prompt="A sunset")
```

**Status**: [ ] Function called via SDK

---

### Via REST API

```bash
curl -X POST https://api.inference.dev/functions/generate_image \
  -H "Authorization: Bearer YOUR_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"prompt": "A sunset"}'
```

**Status**: [ ] Function called via REST API

---

## Deployment Checklist

- [ ] Function tested locally
- [ ] Function code reviewed
- [ ] Dependencies verified
- [ ] Environment variables set (if needed)
- [ ] Function deployed
- [ ] Deployment status verified
- [ ] Deployed function tested
- [ ] Endpoint documented

---

## Troubleshooting

### Deployment Failed
**Problem**: Deployment fails  
**Solution**:
- Check function syntax
- Verify dependencies are available
- Check deployment logs: `app.get_deployment_logs("function_name")`

### Function Not Found After Deployment
**Problem**: Function not accessible after deployment  
**Solution**:
- Verify deployment status
- Check function name spelling
- Verify API key has access

### Timeout Errors
**Problem**: Function times out  
**Solution**:
- Increase timeout in function decorator
- Optimize function code
- Check resource allocation

---

## Next Steps

After deployment:
1. **[Run Inference Jobs](./RUN_INFERENCE_JOBS.md)** - Execute inference tasks
2. **[Monitor Services](../05-manage/MONITOR_SERVICES.md)** - Monitor function performance
3. **[Manage Costs](../05-manage/MANAGE_COSTS.md)** - Track deployment costs

---

## Related Documentation

- **[Create Inference Functions](../02-build/CREATE_INFERENCE_FUNCTIONS.md)** - Function creation guide
- **[Modal Mirror Architecture](../../architecture/MODAL_MIRROR_ARCHITECTURE.md)** - Deployment architecture

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

