# Local Development

**Goal**: Set up local development environment for testing and iteration.

**Time**: 15-20 minutes  
**Prerequisites**: Python installed, Docker (optional)

---

## Local Setup

### Development Mode

```python
from inference_api import app

# Enable development mode
app.config(development=True)

# Run locally
app.run_local()
```

**Status**: [ ] Development mode enabled

---

### Mock Provider

```python
from inference_api.testing import MockProvider

# Use mock provider for testing
app.config(provider=MockProvider())
```

**Status**: [ ] Mock provider configured

---

## Checklist

- [ ] Development mode enabled
- [ ] Mock provider configured
- [ ] Local testing verified

---

## Related Documentation

- **[Testing Workflows](./TESTING_WORKFLOWS.md)** - Testing guide

---

**Last Updated**: 2025-01-28  
**Status**: ✅ Ready for v1.2

