# Run Inference Jobs

**Goal**: Execute inference jobs on the platform.

**Time**: 5 minutes  
**Prerequisites**: Functions deployed

---

## Quick Start

```python
from inference_api import ModelAPI

api = ModelAPI()
result = api.generate_image("runwayml/stable-diffusion-v1-5", "A sunset")
```

---

## Job Execution

### Submit Job

```python
job = api.submit_job(
    function="generate_image",
    input={"prompt": "A sunset", "model": "runwayml/stable-diffusion-v1-5"}
)
```

**Status**: [ ] Job submitted

---

### Monitor Job Status

```python
status = api.get_job_status(job.id)
print(f"Status: {status.state}")
print(f"Progress: {status.progress}%")
```

**Status**: [ ] Job monitored

---

### Get Job Result

```python
result = api.get_job_result(job.id)
result.save("output.png")
```

**Status**: [ ] Result retrieved

---

## Checklist

- [ ] Job submitted
- [ ] Status monitored
- [ ] Result retrieved

---

## Related Documentation

- **[Deploy Functions](./DEPLOY_FUNCTIONS.md)** - Deployment guide
- **[Use Python SDK](../06-develop/USE_PYTHON_SDK.md)** - SDK usage

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

